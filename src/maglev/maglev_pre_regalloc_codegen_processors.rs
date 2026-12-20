// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-pre-regalloc-codegen-processors.h

use crate::lib::__tree::{__tree_iterator_6baa, __tree_node_d314};
use crate::lib::__utility::pair::{__Cr_get_T_598_adfe9, __Cr_get_T_610_8d36b, pair};
use crate::lib::__vector::vector::vector_LoopUsedNodes;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_ValueNode_ptr_NodeUse};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::compiler::backend::instruction::UnallocatedOperand;
use crate::src::copies::base::logging::CmpEQImpl_f9cc;
use crate::src::execution::frames::{BuiltinContinuationFrameInfo, FastConstructStubFrameInfo, UnoptimizedFrameInfo};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation,
    BigIntCompare, BigIntNegate, BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole,
    BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero,
    BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver,
    BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds,
    BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinContinuationDeoptFrame,
    BuiltinStringFromCharCode, BuiltinStringPrototypeCharCodeOrCodePointAt, Call, CallBuiltin, CallForwardVarargs,
    CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike,
    CallWithSpread, ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64,
    ChangeIntPtrToFloat64, ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared,
    CheckConstructResult, CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi,
    CheckFloat64SameValue, CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined,
    CheckHomomorphicMap, CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi,
    CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckTypedArrayBounds,
    CheckTypedArrayValid, CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString,
    CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32,
    CheckedIntPtrToInt32, CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, ConsStringMap, ConstantGapMove, Construct,
    ConstructForwardVarargs, ConstructWithSpread, ConvertHoleToUndefined, ConvertReceiver, CreateArrayLiteral,
    CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral,
    CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak, DefineKeyedOwnGeneric,
    DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, DeoptInfo, EagerDeoptInfo, EnsureWritableFastElements,
    ExtendPropertiesBackingStore, FastCreateClosure, FixedInputNodeTMixin_1_00b7, FixedInputNodeTMixin_1_01b1,
    FixedInputNodeTMixin_1_03a1, FixedInputNodeTMixin_1_050c, FixedInputNodeTMixin_1_055e, FixedInputNodeTMixin_1_056b,
    FixedInputNodeTMixin_1_0626, FixedInputNodeTMixin_1_0696, FixedInputNodeTMixin_1_07fe, FixedInputNodeTMixin_1_0af2,
    FixedInputNodeTMixin_1_0b1a, FixedInputNodeTMixin_1_0de1, FixedInputNodeTMixin_1_0e6d, FixedInputNodeTMixin_1_0ff5,
    FixedInputNodeTMixin_1_1200, FixedInputNodeTMixin_1_13cd, FixedInputNodeTMixin_1_1619, FixedInputNodeTMixin_1_1742,
    FixedInputNodeTMixin_1_17e1, FixedInputNodeTMixin_1_1872, FixedInputNodeTMixin_1_1947, FixedInputNodeTMixin_1_1a6f,
    FixedInputNodeTMixin_1_1be9, FixedInputNodeTMixin_1_1c47, FixedInputNodeTMixin_1_1c55, FixedInputNodeTMixin_1_1cab,
    FixedInputNodeTMixin_1_1fc0, FixedInputNodeTMixin_1_2281, FixedInputNodeTMixin_1_2382, FixedInputNodeTMixin_1_241d,
    FixedInputNodeTMixin_1_255a, FixedInputNodeTMixin_1_25eb, FixedInputNodeTMixin_1_26fd, FixedInputNodeTMixin_1_272e,
    FixedInputNodeTMixin_1_2918, FixedInputNodeTMixin_1_2f73, FixedInputNodeTMixin_1_3257, FixedInputNodeTMixin_1_3567,
    FixedInputNodeTMixin_1_3bd5, FixedInputNodeTMixin_1_3c1b, FixedInputNodeTMixin_1_3d89, FixedInputNodeTMixin_1_4062,
    FixedInputNodeTMixin_1_4185, FixedInputNodeTMixin_1_4232, FixedInputNodeTMixin_1_4626, FixedInputNodeTMixin_1_466a,
    FixedInputNodeTMixin_1_47a2, FixedInputNodeTMixin_1_48f3, FixedInputNodeTMixin_1_4957, FixedInputNodeTMixin_1_4b26,
    FixedInputNodeTMixin_1_4bab, FixedInputNodeTMixin_1_4c72, FixedInputNodeTMixin_1_4d4a, FixedInputNodeTMixin_1_50b4,
    FixedInputNodeTMixin_1_52ed, FixedInputNodeTMixin_1_53f6, FixedInputNodeTMixin_1_5854, FixedInputNodeTMixin_1_5950,
    FixedInputNodeTMixin_1_5a42, FixedInputNodeTMixin_1_5b24, FixedInputNodeTMixin_1_5bed, FixedInputNodeTMixin_1_5d74,
    FixedInputNodeTMixin_1_5e87, FixedInputNodeTMixin_1_6028, FixedInputNodeTMixin_1_6190, FixedInputNodeTMixin_1_662a,
    FixedInputNodeTMixin_1_6755, FixedInputNodeTMixin_1_676b, FixedInputNodeTMixin_1_699f, FixedInputNodeTMixin_1_6b05,
    FixedInputNodeTMixin_1_6b51, FixedInputNodeTMixin_1_6bb8, FixedInputNodeTMixin_1_6c19, FixedInputNodeTMixin_1_6ea6,
    FixedInputNodeTMixin_1_710d, FixedInputNodeTMixin_1_7314, FixedInputNodeTMixin_1_76bd, FixedInputNodeTMixin_1_793d,
    FixedInputNodeTMixin_1_7963, FixedInputNodeTMixin_1_7bb0, FixedInputNodeTMixin_1_7d92, FixedInputNodeTMixin_1_8050,
    FixedInputNodeTMixin_1_81d5, FixedInputNodeTMixin_1_82d7, FixedInputNodeTMixin_1_834a, FixedInputNodeTMixin_1_84f5,
    FixedInputNodeTMixin_1_8556, FixedInputNodeTMixin_1_85a8, FixedInputNodeTMixin_1_8633, FixedInputNodeTMixin_1_86a9,
    FixedInputNodeTMixin_1_86fb, FixedInputNodeTMixin_1_8852, FixedInputNodeTMixin_1_8a27, FixedInputNodeTMixin_1_8a57,
    FixedInputNodeTMixin_1_8cca, FixedInputNodeTMixin_1_8e36, FixedInputNodeTMixin_1_8eb4, FixedInputNodeTMixin_1_8ecb,
    FixedInputNodeTMixin_1_918e, FixedInputNodeTMixin_1_93dc, FixedInputNodeTMixin_1_9715, FixedInputNodeTMixin_1_991e,
    FixedInputNodeTMixin_1_996c, FixedInputNodeTMixin_1_9b74, FixedInputNodeTMixin_1_9c7d, FixedInputNodeTMixin_1_9cf8,
    FixedInputNodeTMixin_1_9d83, FixedInputNodeTMixin_1_9fc7, FixedInputNodeTMixin_1_ConditionalControlNode_Switch,
    FixedInputNodeTMixin_1_TerminalControlNode_Return, FixedInputNodeTMixin_1_a035, FixedInputNodeTMixin_1_a8f0,
    FixedInputNodeTMixin_1_ac14, FixedInputNodeTMixin_1_b043, FixedInputNodeTMixin_1_b1dd, FixedInputNodeTMixin_1_b4c8,
    FixedInputNodeTMixin_1_b540, FixedInputNodeTMixin_1_b541, FixedInputNodeTMixin_1_b7ba, FixedInputNodeTMixin_1_b91f,
    FixedInputNodeTMixin_1_ba65, FixedInputNodeTMixin_1_bd84, FixedInputNodeTMixin_1_bdb9, FixedInputNodeTMixin_1_bded,
    FixedInputNodeTMixin_1_beb6, FixedInputNodeTMixin_1_c0f4, FixedInputNodeTMixin_1_c37c, FixedInputNodeTMixin_1_c3ca,
    FixedInputNodeTMixin_1_c4db, FixedInputNodeTMixin_1_c634, FixedInputNodeTMixin_1_c774, FixedInputNodeTMixin_1_c838,
    FixedInputNodeTMixin_1_c83b, FixedInputNodeTMixin_1_c8d6, FixedInputNodeTMixin_1_cce6, FixedInputNodeTMixin_1_ce0c,
    FixedInputNodeTMixin_1_ce16, FixedInputNodeTMixin_1_cf20, FixedInputNodeTMixin_1_cf83, FixedInputNodeTMixin_1_cf8e,
    FixedInputNodeTMixin_1_d008, FixedInputNodeTMixin_1_d141, FixedInputNodeTMixin_1_d198, FixedInputNodeTMixin_1_d4bd,
    FixedInputNodeTMixin_1_d783, FixedInputNodeTMixin_1_d943, FixedInputNodeTMixin_1_d9b1, FixedInputNodeTMixin_1_d9f9,
    FixedInputNodeTMixin_1_db24, FixedInputNodeTMixin_1_dc06, FixedInputNodeTMixin_1_dcb3, FixedInputNodeTMixin_1_e135,
    FixedInputNodeTMixin_1_e23a, FixedInputNodeTMixin_1_e356, FixedInputNodeTMixin_1_e559, FixedInputNodeTMixin_1_e5c1,
    FixedInputNodeTMixin_1_e640, FixedInputNodeTMixin_1_e75b, FixedInputNodeTMixin_1_eba6, FixedInputNodeTMixin_1_ebba,
    FixedInputNodeTMixin_1_ebc0, FixedInputNodeTMixin_1_ed9b, FixedInputNodeTMixin_1_ee0c, FixedInputNodeTMixin_1_ef71,
    FixedInputNodeTMixin_1_ef96, FixedInputNodeTMixin_1_f1d4, FixedInputNodeTMixin_1_f298, FixedInputNodeTMixin_1_f469,
    FixedInputNodeTMixin_1_f5b5, FixedInputNodeTMixin_1_f5bb, FixedInputNodeTMixin_1_f5e4, FixedInputNodeTMixin_1_f63e,
    FixedInputNodeTMixin_1_f92f, FixedInputNodeTMixin_1_fae6, FixedInputNodeTMixin_1_fc7f, FixedInputNodeTMixin_1_ff01,
    FixedInputNodeTMixin_1_ff17, FixedInputNodeTMixin_1_ffaf, FixedInputNodeTMixin_2_000a, FixedInputNodeTMixin_2_007d,
    FixedInputNodeTMixin_2_0107, FixedInputNodeTMixin_2_0288, FixedInputNodeTMixin_2_0637, FixedInputNodeTMixin_2_0839,
    FixedInputNodeTMixin_2_0d0c, FixedInputNodeTMixin_2_1de4, FixedInputNodeTMixin_2_22b5, FixedInputNodeTMixin_2_2590,
    FixedInputNodeTMixin_2_27e8, FixedInputNodeTMixin_2_2bfb, FixedInputNodeTMixin_2_2c6d, FixedInputNodeTMixin_2_302c,
    FixedInputNodeTMixin_2_31a7, FixedInputNodeTMixin_2_332c, FixedInputNodeTMixin_2_35e2, FixedInputNodeTMixin_2_37a7,
    FixedInputNodeTMixin_2_3c72, FixedInputNodeTMixin_2_3c75, FixedInputNodeTMixin_2_3dc3, FixedInputNodeTMixin_2_45d1,
    FixedInputNodeTMixin_2_498a, FixedInputNodeTMixin_2_4cc2, FixedInputNodeTMixin_2_4fdc, FixedInputNodeTMixin_2_5035,
    FixedInputNodeTMixin_2_50ad, FixedInputNodeTMixin_2_51c0, FixedInputNodeTMixin_2_5216, FixedInputNodeTMixin_2_55c4,
    FixedInputNodeTMixin_2_59d8, FixedInputNodeTMixin_2_5a2f, FixedInputNodeTMixin_2_5e7e, FixedInputNodeTMixin_2_5f38,
    FixedInputNodeTMixin_2_5fdf, FixedInputNodeTMixin_2_6368, FixedInputNodeTMixin_2_655c, FixedInputNodeTMixin_2_6a60,
    FixedInputNodeTMixin_2_6df7, FixedInputNodeTMixin_2_712a, FixedInputNodeTMixin_2_78e0, FixedInputNodeTMixin_2_78ef,
    FixedInputNodeTMixin_2_7f18, FixedInputNodeTMixin_2_7f6c, FixedInputNodeTMixin_2_7fdc, FixedInputNodeTMixin_2_81c0,
    FixedInputNodeTMixin_2_8310, FixedInputNodeTMixin_2_8606, FixedInputNodeTMixin_2_86bc, FixedInputNodeTMixin_2_870a,
    FixedInputNodeTMixin_2_89df, FixedInputNodeTMixin_2_8edd, FixedInputNodeTMixin_2_95d8, FixedInputNodeTMixin_2_966b,
    FixedInputNodeTMixin_2_9b2d, FixedInputNodeTMixin_2_9c3a, FixedInputNodeTMixin_2_9d39, FixedInputNodeTMixin_2_9e94,
    FixedInputNodeTMixin_2_9f7d, FixedInputNodeTMixin_2_a063, FixedInputNodeTMixin_2_a0ed, FixedInputNodeTMixin_2_a18b,
    FixedInputNodeTMixin_2_a34a, FixedInputNodeTMixin_2_a535, FixedInputNodeTMixin_2_a707, FixedInputNodeTMixin_2_aab1,
    FixedInputNodeTMixin_2_ab75, FixedInputNodeTMixin_2_aca4, FixedInputNodeTMixin_2_b0fb, FixedInputNodeTMixin_2_b1f9,
    FixedInputNodeTMixin_2_b2c6, FixedInputNodeTMixin_2_b45f, FixedInputNodeTMixin_2_bbfa, FixedInputNodeTMixin_2_be1d,
    FixedInputNodeTMixin_2_c44e, FixedInputNodeTMixin_2_c4a9, FixedInputNodeTMixin_2_cab1, FixedInputNodeTMixin_2_cc8f,
    FixedInputNodeTMixin_2_cdb6, FixedInputNodeTMixin_2_cfc3, FixedInputNodeTMixin_2_d17f, FixedInputNodeTMixin_2_d30f,
    FixedInputNodeTMixin_2_d4df, FixedInputNodeTMixin_2_d624, FixedInputNodeTMixin_2_d686, FixedInputNodeTMixin_2_db9f,
    FixedInputNodeTMixin_2_dc4d, FixedInputNodeTMixin_2_dcef, FixedInputNodeTMixin_2_e083, FixedInputNodeTMixin_2_eac7,
    FixedInputNodeTMixin_2_ec87, FixedInputNodeTMixin_2_efae, FixedInputNodeTMixin_2_f401, FixedInputNodeTMixin_2_f53a,
    FixedInputNodeTMixin_2_f8a7, FixedInputNodeTMixin_2_fee4, FixedInputNodeTMixin_2_ff33, FixedInputNodeTMixin_3_0018,
    FixedInputNodeTMixin_3_0545, FixedInputNodeTMixin_3_07d4, FixedInputNodeTMixin_3_08e9, FixedInputNodeTMixin_3_0cf0,
    FixedInputNodeTMixin_3_0d46, FixedInputNodeTMixin_3_10f7, FixedInputNodeTMixin_3_5744, FixedInputNodeTMixin_3_5a2d,
    FixedInputNodeTMixin_3_6a5c, FixedInputNodeTMixin_3_6a92, FixedInputNodeTMixin_3_709d, FixedInputNodeTMixin_3_7db9,
    FixedInputNodeTMixin_3_8d2b, FixedInputNodeTMixin_3_daf4, FixedInputNodeTMixin_3_e9b4, FixedInputNodeTMixin_3_eca9,
    FixedInputNodeTMixin_3_f47a, FixedInputNodeTMixin_3_f776, FixedInputNodeTMixin_4_23c6, FixedInputNodeTMixin_4_720a,
    FixedInputNodeTMixin_4_9205, FixedInputNodeTMixin_4_a4d1, FixedInputNodeTMixin_4_e4c7, FixedInputNodeTMixin_4_f29a,
    FixedInputNodeTMixin_4_fda4, FixedInputNodeTMixin_5_357d, FixedInputNodeTMixin_5_4cf4, FixedInputNodeTMixin_5_74f0,
    FixedInputNodeTMixin_5_af98, Float64Abs, Float64Add, Float64Compare, Float64Constant, Float64CountLeadingZeros,
    Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min,
    Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64SameValue,
    Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString,
    Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    InlinedArgumentsDeoptFrame, Input, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd,
    Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros,
    Int32Decrement, Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment,
    Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits,
    Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical,
    Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped,
    IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, InterpretedDeoptFrame, Jump, JumpLoop, LazyDeoptInfo,
    LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer, LoadDictionaryField,
    LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement, LoadEnumCacheLength,
    LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal, LoadHoleyFixedDoubleArrayElement,
    LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node, NodeBase,
    NodeBase_InputAllocationPolicy, NodeTMixin, NodeTMixin_0057, NodeTMixin_01ac, NodeTMixin_02b5, NodeTMixin_02f9,
    NodeTMixin_0335, NodeTMixin_043e, NodeTMixin_048f, NodeTMixin_061c, NodeTMixin_06e9, NodeTMixin_07ee,
    NodeTMixin_07f6, NodeTMixin_085d, NodeTMixin_0867, NodeTMixin_0a1a, NodeTMixin_0bb3, NodeTMixin_0c6c,
    NodeTMixin_0c85, NodeTMixin_0d80, NodeTMixin_0dd0, NodeTMixin_0df8, NodeTMixin_0e4f, NodeTMixin_0f03,
    NodeTMixin_0f9c, NodeTMixin_0faa, NodeTMixin_1007, NodeTMixin_104c, NodeTMixin_106f, NodeTMixin_10cc,
    NodeTMixin_119d, NodeTMixin_11b7, NodeTMixin_11b9, NodeTMixin_1228, NodeTMixin_1238, NodeTMixin_1262,
    NodeTMixin_1287, NodeTMixin_12c8, NodeTMixin_12dd, NodeTMixin_1310, NodeTMixin_160b, NodeTMixin_16ea,
    NodeTMixin_16ed, NodeTMixin_173b, NodeTMixin_1751, NodeTMixin_1792, NodeTMixin_17d8, NodeTMixin_17e1,
    NodeTMixin_19d5, NodeTMixin_1a77, NodeTMixin_1ae3, NodeTMixin_1b26, NodeTMixin_1b3a, NodeTMixin_1b6a,
    NodeTMixin_1bcb, NodeTMixin_1c09, NodeTMixin_1d5d, NodeTMixin_1e55, NodeTMixin_1f95, NodeTMixin_1fc1,
    NodeTMixin_2249, NodeTMixin_22f7, NodeTMixin_2313, NodeTMixin_237b, NodeTMixin_25ad, NodeTMixin_25df,
    NodeTMixin_2698, NodeTMixin_26e3, NodeTMixin_2883, NodeTMixin_2906, NodeTMixin_2a5a, NodeTMixin_2c30,
    NodeTMixin_2d3e, NodeTMixin_2d64, NodeTMixin_2f81, NodeTMixin_3438, NodeTMixin_343a, NodeTMixin_3479,
    NodeTMixin_3498, NodeTMixin_35dc, NodeTMixin_379a, NodeTMixin_37b8, NodeTMixin_3879, NodeTMixin_3944,
    NodeTMixin_39cd, NodeTMixin_3b83, NodeTMixin_3c6b, NodeTMixin_3dbb, NodeTMixin_3ef6, NodeTMixin_41e7,
    NodeTMixin_428c, NodeTMixin_435f, NodeTMixin_442a, NodeTMixin_44a4, NodeTMixin_4571, NodeTMixin_4922,
    NodeTMixin_4934, NodeTMixin_49ba, NodeTMixin_4ae2, NodeTMixin_4b6e, NodeTMixin_4c26, NodeTMixin_4c47,
    NodeTMixin_4d66, NodeTMixin_4dd4, NodeTMixin_4dd9, NodeTMixin_4f82, NodeTMixin_500b, NodeTMixin_5388,
    NodeTMixin_53d5, NodeTMixin_5411, NodeTMixin_5482, NodeTMixin_54b6, NodeTMixin_5507, NodeTMixin_550a,
    NodeTMixin_552b, NodeTMixin_55e0, NodeTMixin_56aa, NodeTMixin_56f3, NodeTMixin_5750, NodeTMixin_58d3,
    NodeTMixin_58ef, NodeTMixin_59cc, NodeTMixin_59cd, NodeTMixin_59f6, NodeTMixin_5a47, NodeTMixin_5c6a,
    NodeTMixin_5c9c, NodeTMixin_5d44, NodeTMixin_5f6b, NodeTMixin_612d, NodeTMixin_6138, NodeTMixin_61be,
    NodeTMixin_61c7, NodeTMixin_625c, NodeTMixin_6402, NodeTMixin_6453, NodeTMixin_6499, NodeTMixin_6510,
    NodeTMixin_6565, NodeTMixin_65be, NodeTMixin_6630, NodeTMixin_664d, NodeTMixin_6846, NodeTMixin_68a5,
    NodeTMixin_6941, NodeTMixin_698c, NodeTMixin_69b3, NodeTMixin_6d52, NodeTMixin_6dbd, NodeTMixin_6e74,
    NodeTMixin_6fdc, NodeTMixin_70aa, NodeTMixin_7215, NodeTMixin_722d, NodeTMixin_74c1, NodeTMixin_77df,
    NodeTMixin_7854, NodeTMixin_7928, NodeTMixin_7a33, NodeTMixin_7b30, NodeTMixin_7b6b, NodeTMixin_7bff,
    NodeTMixin_7c52, NodeTMixin_7d95, NodeTMixin_7de0, NodeTMixin_7e10, NodeTMixin_7f04, NodeTMixin_7fad,
    NodeTMixin_7fc9, NodeTMixin_7fd2, NodeTMixin_8153, NodeTMixin_8185, NodeTMixin_8254, NodeTMixin_82ea,
    NodeTMixin_8367, NodeTMixin_85fa, NodeTMixin_8695, NodeTMixin_874e, NodeTMixin_88d9, NodeTMixin_8a54,
    NodeTMixin_8d49, NodeTMixin_8f71, NodeTMixin_9077, NodeTMixin_90b7, NodeTMixin_9119, NodeTMixin_9492,
    NodeTMixin_961d, NodeTMixin_967e, NodeTMixin_96c2, NodeTMixin_9723, NodeTMixin_97d4, NodeTMixin_985a,
    NodeTMixin_994c, NodeTMixin_9b72, NodeTMixin_9c14, NodeTMixin_9c46, NodeTMixin_9c4e, NodeTMixin_9f93,
    NodeTMixin_NodeTMixin_Node_Dead_Dead, NodeTMixin_NodeTMixin_Node_Retain_Retain,
    NodeTMixin_NodeTMixin_ValueNode_Call_Call, NodeTMixin_a094, NodeTMixin_a119, NodeTMixin_a1a4, NodeTMixin_a23f,
    NodeTMixin_a243, NodeTMixin_a34f, NodeTMixin_a393, NodeTMixin_a446, NodeTMixin_a4aa, NodeTMixin_a6c1,
    NodeTMixin_a6f9, NodeTMixin_a9ac, NodeTMixin_aa26, NodeTMixin_aa42, NodeTMixin_aaed, NodeTMixin_ac09,
    NodeTMixin_ad1d, NodeTMixin_adb8, NodeTMixin_ae66, NodeTMixin_af54, NodeTMixin_b0ea, NodeTMixin_b115,
    NodeTMixin_b22f, NodeTMixin_b4fb, NodeTMixin_b5ee, NodeTMixin_b6fb, NodeTMixin_b704, NodeTMixin_b83e,
    NodeTMixin_b841, NodeTMixin_b9a0, NodeTMixin_b9d8, NodeTMixin_ba4d, NodeTMixin_bb05, NodeTMixin_bc03,
    NodeTMixin_bca3, NodeTMixin_bd19, NodeTMixin_bd50, NodeTMixin_bd79, NodeTMixin_be7c, NodeTMixin_c0a0,
    NodeTMixin_c26d, NodeTMixin_c2b3, NodeTMixin_c34b, NodeTMixin_c362, NodeTMixin_c46c, NodeTMixin_c5d8,
    NodeTMixin_c602, NodeTMixin_c783, NodeTMixin_c7ea, NodeTMixin_c896, NodeTMixin_c949, NodeTMixin_c9b9,
    NodeTMixin_cab2, NodeTMixin_cb68, NodeTMixin_cc43, NodeTMixin_cc8a, NodeTMixin_ccae, NodeTMixin_cccb,
    NodeTMixin_cce4, NodeTMixin_cdef, NodeTMixin_cfc7, NodeTMixin_d0ba, NodeTMixin_d0e5, NodeTMixin_d122,
    NodeTMixin_d1a7, NodeTMixin_d29e, NodeTMixin_d404, NodeTMixin_d53d, NodeTMixin_d5ac, NodeTMixin_d627,
    NodeTMixin_d787, NodeTMixin_d79e, NodeTMixin_d9dc, NodeTMixin_dbcd, NodeTMixin_dcb0, NodeTMixin_ddc7,
    NodeTMixin_dde6, NodeTMixin_df67, NodeTMixin_dfc0, NodeTMixin_e044, NodeTMixin_e095, NodeTMixin_e09c,
    NodeTMixin_e12a, NodeTMixin_e1a1, NodeTMixin_e1a5, NodeTMixin_e1d0, NodeTMixin_e247, NodeTMixin_e448,
    NodeTMixin_e47e, NodeTMixin_e486, NodeTMixin_e540, NodeTMixin_e5ba, NodeTMixin_e66e, NodeTMixin_e707,
    NodeTMixin_e72f, NodeTMixin_ea1a, NodeTMixin_eaba, NodeTMixin_ec9d, NodeTMixin_ecba, NodeTMixin_ecd1,
    NodeTMixin_ecd6, NodeTMixin_edd3, NodeTMixin_ef3e, NodeTMixin_ef5c, NodeTMixin_efa0, NodeTMixin_f03a,
    NodeTMixin_f089, NodeTMixin_f11a, NodeTMixin_f255, NodeTMixin_f26e, NodeTMixin_f39e, NodeTMixin_f545,
    NodeTMixin_f5fe, NodeTMixin_f6a1, NodeTMixin_f6fd, NodeTMixin_f79e, NodeTMixin_f8ff, NodeTMixin_fa1b,
    NodeTMixin_fa88, NodeTMixin_fc16, NodeTMixin_fec1, NumberToString, ObjectIsArray, Phi, ProcessWasmArgument,
    ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return,
    ReturnedValue, RootConstant, SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric,
    SetPendingMessage, SetPrototypeHas, SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier,
    StoreDoubleConstantTypedArrayElement, StoreDoubleDataViewElement, StoreDoubleTypedArrayElement,
    StoreFixedArrayElementNoWriteBarrier, StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement,
    StoreFixedDoubleArrayElementT, StoreFixedDoubleArrayHole, StoreFixedHoleyDoubleArrayElement, StoreFloat64,
    StoreFloat64ContextCell, StoreGlobal, StoreInArrayLiteralGeneric, StoreInt32, StoreInt32ContextCell,
    StoreInt32DataViewElement, StoreIntConstantTypedArrayElement, StoreIntTypedArrayElement, StoreMap,
    StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier,
    StoreTrustedPointerFieldWithWriteBarrier, StringAt, StringConcat, StringEqual, StringIndexOf, StringLength,
    StringLocaleCompareIntl, StringSlice, StringSubstring, Switch, TaggedCountLeadingZeros, TaggedEqual,
    TaggedIndexConstant, TaggedNotEqual, TerminalControlNode, TestInstanceOf, TestTypeOf, TestUndetectable, Throw,
    ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole,
    ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName, ToNumberOrNumeric, ToObject, ToString,
    TransitionAndStoreArrayElement, TransitionElementsKind, TransitionElementsKindOrCheckMap, Trap,
    TruncateCheckedNumberAsSafeIntToInt32, TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32,
    TruncateFloat64ToInt32, TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnconditionalControlNode, UnsafeFloat64ToHoleyFloat64,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32,
    UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64,
    UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag,
    UnwrapStringWrapper, UpdateJSArrayLength, ValueNode, VarargsNodeTMixin, VirtualObject, WeakMapPrototypeGet,
    deopt_frame_frame_type, maglev_NodeTMixin_1455_f1455,
};
use crate::src::maglev::maglev_regalloc::RegallocBlockInfo;
use crate::src::maglev::maglev_regalloc_data::{kAllocatableDoubleRegisterCount, kAllocatableGeneralRegisterCount};
use crate::src::maglev::maglev_regalloc_node_info::{
    InputLocation, RegallocNodeInfo, RegallocValueNodeInfo, ValueLocation, kFirstValidNodeId, kInvalidNodeId,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_1ad9, raw_hash_set_1ad9_iterator,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocNodeInfoAllocationProcessor {
    pub zone_: *mut Zone,
}

impl RegallocNodeInfoAllocationProcessor {
    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) { (*this).zone_ = Graph::zone(graph); }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ValueNode_ptr(
        this: *mut Self,
        node: *mut ValueNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        NodeBase::set_regalloc_info(
            &raw mut (*node).base.base,
            Zone::New_RegallocValueNodeInfo(
                (*this).zone_,
                (*this).zone_,
                NodeBase::input_count(&raw const (*node).base.base),
                ValueNode::GetMachineRepresentation(node),
            ) as *mut RegallocNodeInfo,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        NodeBase::set_regalloc_info(
            node,
            Zone::internal_New_T_102_41a51::<RegallocNodeInfo>(
                (*this).zone_,
                RegallocNodeInfo::new((*this).zone_, NodeBase::input_count(node)),
            ),
        );
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueLocationConstraintProcessor {
    pub _empty: u8,
}

impl ValueLocationConstraintProcessor {
    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap_ptr(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TransitionElementsKindOrCheckMap::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Compare_ptr(
        this: *mut Self,
        node: *mut Float64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Compare::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericAdd_ptr(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericAdd::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap_ptr(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckMapsWithAlreadyLoadedMap::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiTagIntPtr::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements_ptr(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaybeGrowFastElements::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32DivideWithOverflow::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation_ptr(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BigIntBinaryOperation::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetContinuationPreservedEmbedderData_ptr(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SetContinuationPreservedEmbedderData::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetIterator_ptr(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GetIterator::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual_ptr(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericLessThanOrEqual::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsHole_ptr(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfFloat64IsHole::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfToBooleanTrue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField_ptr(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadTaggedField::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertInt32_ptr(
        this: *mut Self,
        node: *mut AssertInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssertInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeMap_ptr(
        this: *mut Self,
        node: *mut AssumeMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssumeMap::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant_ptr(
        this: *mut Self,
        node: *mut Uint32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Uint32Constant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32Compare_ptr(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfInt32Compare::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadUnsignedIntTypedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary_ptr(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Ieee754Unary::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal_ptr(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadGlobal::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual_ptr(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericStrictEqual::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadUnsignedIntConstantTypedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32AbsWithOverflow::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToUint8Clamped_ptr(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedNumberOrOddballToUint8Clamped::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs_ptr(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConstructForwardVarargs::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64AsSafeIntToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateHoleyFloat64AsSafeIntToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined_ptr(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckJSReceiverOrNullOrUndefined::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Dead_ptr(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol_ptr(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckSymbol::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole_ptr(
        this: *mut Self,
        node: *mut CheckNotHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckNotHole::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedEqual_ptr(
        this: *mut Self,
        node: *mut TaggedEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TaggedEqual::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsUndefinedOrHole_ptr(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfFloat64IsUndefinedOrHole::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot_ptr(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadContextSlot::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore_ptr(
        this: *mut Self,
        node: *mut GeneratorStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GeneratorStore::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeIntPtrToFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32_ptr(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckValueEqualsInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiTagInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt_ptr(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckMapsWithMigrationAndDeopt::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction_ptr(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallKnownJSFunction::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult_ptr(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckDerivedConstructResult::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstantGapMove_ptr(
        this: *mut Self,
        node: *mut ConstantGapMove,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConstantGapMove::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole_ptr(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ThrowReferenceErrorIfTdzHole::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiUntag::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32_ptr(
        this: *mut Self,
        node: *mut LoadInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeUint32ToHoleyFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt_ptr(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeNumberToFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDoubleConstantTypedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreIntTypedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Trap_ptr(this: *mut Self, node: *mut Trap, state: *const ProcessingState) -> ProcessResult {
        Trap::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSmi_ptr(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckSmi::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateClosure_ptr(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateClosure::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray_ptr(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ObjectIsArray::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock_ptr(
        this: *mut Self,
        node: *mut AllocationBlock,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AllocationBlock::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32_ptr(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedFloat64ToSmiSizedInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToObject_ptr(
        this: *mut Self,
        node: *mut ToObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToObject::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt_ptr(
        this: *mut Self,
        node: *mut Float64Sqrt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Sqrt::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString_ptr(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckValueEqualsString::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Deopt_ptr(this: *mut Self, node: *mut Deopt, state: *const ProcessingState) -> ProcessResult {
        Deopt::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue_ptr(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckDynamicValue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInNext_ptr(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ForInNext::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual_ptr(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericGreaterThanOrEqual::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject_ptr(
        this: *mut Self,
        node: *mut CheckHeapObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckHeapObject::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap_ptr(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckHomomorphicMap::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext_ptr(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateFunctionContext::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64_ptr(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64ToSilencedFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RootConstant_ptr(
        this: *mut Self,
        node: *mut RootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RootConstant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeadValue_ptr(
        this: *mut Self,
        node: *mut DeadValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        DeadValue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32AddWithOverflow::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Add_ptr(
        this: *mut Self,
        node: *mut Int32Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Add::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedHoleyDoubleArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFixedDoubleArrayElementT::<StoreFixedHoleyDoubleArrayElement, 4>::maglev_SetValueLocationConstraints_6aa38(
            node as *mut StoreFixedDoubleArrayElementT<StoreFixedHoleyDoubleArrayElement, 4>,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements_ptr(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateFastArrayElements::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate_ptr(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BigIntNegate::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringPrototypeCharCodeOrCodePointAt_ptr(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BuiltinStringPrototypeCharCodeOrCodePointAt::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32_ptr(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndetectable_ptr(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfUndetectable::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread_ptr(
        this: *mut Self,
        node: *mut CallWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallWithSpread::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric_ptr(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GetKeyedGeneric::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi_ptr(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckUint32IsSmi::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical_ptr(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericShiftRightLogical::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Add_ptr(
        this: *mut Self,
        node: *mut Float64Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Add::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength_ptr(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadEnumCacheLength::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32MultiplyWithOverflow::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        Phi::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue_ptr(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ReturnedValue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSubstring_ptr(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringSubstring::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore_ptr(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ExtendPropertiesBackingStore::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds_ptr(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckTypedArrayBounds::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32BitwiseAnd::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric_ptr(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadNamedGeneric::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean_ptr(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64ToBoolean::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract_ptr(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Subtract::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength_ptr(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UpdateJSArrayLength::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver_ptr(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConvertReceiver::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedHoleyFloat64ToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement_ptr(
        this: *mut Self,
        node: *mut Int32Decrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Decrement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded_ptr(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MigrateMapIfNeeded::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadSignedIntConstantTypedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged_ptr(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        HoleyFloat64ToTagged::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeInt32ToHoleyFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight_ptr(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericShiftRight::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckString_ptr(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckString::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringConcat_ptr(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringConcat::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreDoubleTypedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan_ptr(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericLessThan::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateFloat64ToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr_ptr(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericBitwiseOr::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined_ptr(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConvertHoleToUndefined::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode_ptr(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BuiltinStringFromCharCode::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw_ptr(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        Throw::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting_ptr(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MajorGCForCompilerTesting::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement_ptr(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiDecrement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Switch_ptr(
        this: *mut Self,
        node: *mut Switch,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Switch::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric_ptr(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SetKeyedGeneric::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue_ptr(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GetSecondReturnedValue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RegisterInput_ptr(
        this: *mut Self,
        node: *mut RegisterInput,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegisterInput::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral_ptr(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateShallowArrayLiteral::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan_ptr(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericGreaterThan::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RestLength_ptr(
        this: *mut Self,
        node: *mut RestLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RestLength::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConsStringMap_ptr(
        this: *mut Self,
        node: *mut ConsStringMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConsStringMap::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Constant_ptr(
        this: *mut Self,
        node: *mut Float64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Constant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric_ptr(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        DefineKeyedOwnGeneric::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Retain_ptr(
        this: *mut Self,
        node: *mut Retain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Retain::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Construct_ptr(
        this: *mut Self,
        node: *mut Construct,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Construct::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaps_ptr(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckMaps::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength_ptr(
        this: *mut Self,
        node: *mut ArgumentsLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ArgumentsLength::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin_ptr(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallKnownBuiltin::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable_ptr(
        this: *mut Self,
        node: *mut TestUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TestUndetectable::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ModulusWithOverflow::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros_ptr(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64CountLeadingZeros::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd_ptr(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericBitwiseAnd::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedNumberToFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper_ptr(
        this: *mut Self,
        node: *mut UnwrapStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnwrapStringWrapper::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32_ptr(
        this: *mut Self,
        node: *mut AssertRangeInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssertRangeInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition_ptr(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckInt32Condition::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged_ptr(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64ToTagged::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeFloat64ToHoleyFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDivide_ptr(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericDivide::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber_ptr(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        IntPtrToNumber::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateCheckedNumberAsSafeIntToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateCheckedNumberAsSafeIntToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InitialValue_ptr(
        this: *mut Self,
        node: *mut InitialValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        InitialValue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringAt_ptr(
        this: *mut Self,
        node: *mut StringAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringAt::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreMap_ptr(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreMap::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeUint32ToFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfTypedArrayBounds_ptr(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfTypedArrayBounds::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros_ptr(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32CountLeadingZeros::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber_ptr(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Uint32ToNumber::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32BitwiseOr::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi_ptr(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckIntPtrIsSmi::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction_ptr(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallKnownApiFunction::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreContextSlotWithWriteBarrier::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole_ptr(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        HoleyFloat64IsUndefinedOrHole::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement_ptr(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericIncrement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled_ptr(
        this: *mut Self,
        node: *mut AssertPeeled,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssertPeeled::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedNumberOrOddballToHoleyFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HeapConstant_ptr(
        this: *mut Self,
        node: *mut HeapConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        HeapConstant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToString_ptr(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ToString::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell_ptr(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFloat64ContextCell::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric_ptr(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        DefineNamedOwnGeneric::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot_ptr(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericBitwiseNot::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField_ptr(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDictionaryField::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Abort_ptr(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        Abort::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet_ptr(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        WeakMapPrototypeGet::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedNumberOrOddballToFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiTagHoleyFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped_ptr(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Uint32ToUint8Clamped::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType_ptr(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckInstanceType::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSlice_ptr(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringSlice::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiTagFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft_ptr(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ShiftLeft::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeHoleyFloat64ToFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant_ptr(
        this: *mut Self,
        node: *mut IntPtrConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        IntPtrConstant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract_ptr(
        this: *mut Self,
        node: *mut Int32Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Subtract::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Call_ptr(this: *mut Self, node: *mut Call, state: *const ProcessingState) -> ProcessResult {
        Call::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeNumberOrOddballToFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32_ptr(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedIntPtrToUint32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString_ptr(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedInternalizedString::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValue_ptr(
        this: *mut Self,
        node: *mut CheckValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckValue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32NegateWithOverflow::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedUint32ToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFixedDoubleArrayElementT::<StoreFixedDoubleArrayElement, 3>::maglev_SetValueLocationConstraints_43266(
            node as *mut StoreFixedDoubleArrayElementT<StoreFixedDoubleArrayElement, 3>,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl_ptr(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringLocaleCompareIntl::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadHoleyFixedDoubleArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadFixedDoubleArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult_ptr(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckConstructResult::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck_ptr(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FunctionEntryStackCheck::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiSizedInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty_ptr(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        DeleteProperty::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32BitwiseXor::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber_ptr(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ToNumber::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ShiftRight::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeFloat64ToHoleyFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateFloat64AsSafeIntToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeType_ptr(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssumeType::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallRuntime_ptr(
        this: *mut Self,
        node: *mut CallRuntime,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallRuntime::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToString_ptr(
        this: *mut Self,
        node: *mut ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToString::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid_ptr(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckTypedArrayValid::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert_ptr(
        this: *mut Self,
        node: *mut TurbofanStaticAssert,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TurbofanStaticAssert::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi_ptr(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckFloat64IsSmi::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd_ptr(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64SpeculateSafeAdd::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeFloat64ToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot_ptr(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToBooleanLogicalNot::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral_ptr(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateObjectLiteral::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64NotHoleOrUndefined_ptr(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckHoleyFloat64NotHoleOrUndefined::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadFixedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfSmi_ptr(
        this: *mut Self,
        node: *mut BranchIfSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfSmi::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped_ptr(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ToUint8Clamped::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared_ptr(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckCacheIndicesNotCleared::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericEqual_ptr(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericEqual::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfHoleyFloat64ToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfHoleyFloat64ToBooleanTrue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32_ptr(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedInt32ToUint32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject_ptr(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GetTemplateObject::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiTagUint32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedNumberToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTrustedPointerFieldWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreTrustedPointerFieldWithWriteBarrier::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply_ptr(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericMultiply::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros_ptr(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TaggedCountLeadingZeros::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor_ptr(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericBitwiseXor::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft_ptr(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericShiftLeft::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements_ptr(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ArgumentsElements::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64ToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfFloat64ToBooleanTrue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiTagIntPtr::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas_ptr(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SetPrototypeHas::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiTagFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric_ptr(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadNamedFromSuperGeneric::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind_ptr(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TransitionElementsKind::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements_ptr(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        EnsureWritableFastElements::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GapMove_ptr(
        this: *mut Self,
        node: *mut GapMove,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GapMove::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell_ptr(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreSmiContextCell::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedIntPtrToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined_ptr(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckNotUndefined::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32ToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfInt32ToBooleanTrue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure_ptr(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FastCreateClosure::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Increment_ptr(
        this: *mut Self,
        node: *mut Int32Increment,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Increment::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf_ptr(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TestTypeOf::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop_ptr(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        JumpLoop::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateUnsafeNumberAsSafeIntToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateUnsafeNumberAsSafeIntToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallSelf_ptr(
        this: *mut Self,
        node: *mut CallSelf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallSelf::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray_ptr(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AllocateElementsArray::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread_ptr(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ConstructWithSpread::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32SubtractWithOverflow::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedFloat64ToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDoubleTypedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DebugBreak_ptr(
        this: *mut Self,
        node: *mut DebugBreak,
        state: *const ProcessingState,
    ) -> ProcessResult {
        DebugBreak::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateHoleyFloat64ToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateUint32ToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeNumberOrOddballToHoleyFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement_ptr(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreInt32DataViewElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedNotEqual_ptr(
        this: *mut Self,
        node: *mut TaggedNotEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TaggedNotEqual::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiConstant_ptr(
        this: *mut Self,
        node: *mut SmiConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SmiConstant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits_ptr(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32MultiplyOverflownBits::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare_ptr(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ForInPrepare::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer_ptr(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDataViewDataPointer::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Negate_ptr(
        this: *mut Self,
        node: *mut Float64Negate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Negate::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Abs_ptr(
        this: *mut Self,
        node: *mut Float64Abs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Abs::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32_ptr(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64RoundToFloat32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue_ptr(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckFloat64SameValue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement_ptr(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadUint32DataViewElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToString_ptr(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64ToString::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain_ptr(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        HasInPrototypeChain::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32DecrementWithOverflow::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs_ptr(
        this: *mut Self,
        node: *mut CallForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallForwardVarargs::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64_ptr(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole_ptr(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ThrowSuperNotCalledIfTdzHole::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant_ptr(
        this: *mut Self,
        node: *mut TrustedConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TrustedConstant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump_ptr(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckpointedJump::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32IncrementWithOverflow::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply_ptr(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Multiply::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreIntConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreIntConstantTypedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LogicalNot_ptr(
        this: *mut Self,
        node: *mut LogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LogicalNot::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric_ptr(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToNumberOrNumeric::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells_ptr(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadContextSlotNoCells::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin_ptr(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallBuiltin::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Jump_ptr(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        Jump::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeHoleyFloat64ToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball_ptr(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckStringOrOddball::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_VirtualObject_ptr(
        this: *mut Self,
        node: *mut VirtualObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        VirtualObject::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreTaggedFieldWithWriteBarrier::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64Compare_ptr(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfFloat64Compare::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToName_ptr(
        this: *mut Self,
        node: *mut ToName,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToName::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare_ptr(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BigIntCompare::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleConstantTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreDoubleConstantTypedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi_ptr(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckHoleyFloat64IsSmi::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop_ptr(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ReduceInterruptBudgetForLoop::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral_ptr(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateArrayLiteral::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument_ptr(
        this: *mut Self,
        node: *mut ProcessWasmArgument,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessWasmArgument::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant_ptr(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        HoleyFloat64Constant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32BitwiseAndNonZero_ptr(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfInt32BitwiseAndNonZero::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement_ptr(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDoubleDataViewElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper_ptr(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckStringOrStringWrapper::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength_ptr(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadDataViewByteLength::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided_ptr(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssertEscapeAnalysisElided::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Divide_ptr(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Divide::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary_ptr(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Ieee754Binary::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable_ptr(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckDetectableCallable::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64_ptr(
        this: *mut Self,
        node: *mut AssertRangeFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssertRangeFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract_ptr(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericSubtract::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped_ptr(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64ToUint8Clamped::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiTagHoleyFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex_ptr(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadTaggedFieldByFieldIndex::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf_ptr(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringIndexOf::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf_ptr(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TestInstanceOf::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiTagUint32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag_ptr(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiUntag::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor_ptr(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ThrowIfNotSuperConstructor::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral_ptr(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateShallowObjectLiteral::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfIntPtrToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfIntPtrToBooleanTrue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericModulus_ptr(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericModulus::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation_ptr(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        InlinedAllocation::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus_ptr(
        this: *mut Self,
        node: *mut Float64Modulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Modulus::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Round_ptr(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Round::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreTaggedFieldNoWriteBarrier::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Max_ptr(
        this: *mut Self,
        node: *mut Float64Max,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Max::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringEqual_ptr(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringEqual::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate_ptr(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Exponentiate::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeSmiTagInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue_ptr(
        this: *mut Self,
        node: *mut Float64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64SameValue::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean_ptr(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ToBoolean::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister_ptr(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GeneratorRestoreRegister::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell_ptr(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreInt32ContextCell::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NumberToString_ptr(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        NumberToString::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds_ptr(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckJSDataViewBounds::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement_ptr(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreDoubleDataViewElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32_ptr(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedFloat64ToUint32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike_ptr(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallWithArrayLike::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement_ptr(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadInt32DataViewElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToSmiSizedInt32_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedHoleyFloat64ToSmiSizedInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedArrayElementNoWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFixedArrayElementNoWriteBarrier::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply_ptr(
        this: *mut Self,
        node: *mut Int32Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Multiply::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet_ptr(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MapPrototypeGet::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Identity_ptr(
        this: *mut Self,
        node: *mut Identity,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Identity::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateCheckedNumberOrOddballToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateCheckedNumberOrOddballToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Constant_ptr(
        this: *mut Self,
        node: *mut Int32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Constant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType_ptr(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckMaglevType::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate_ptr(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericExponentiate::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Compare_ptr(
        this: *mut Self,
        node: *mut Int32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Compare::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Divide_ptr(
        this: *mut Self,
        node: *mut Int32Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32Divide::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetContinuationPreservedEmbedderData_ptr(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GetContinuationPreservedEmbedderData::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole_ptr(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFixedDoubleArrayHole::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedHoleyFloat64ToFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperAlreadyCalledIfNotTdzHole_ptr(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ThrowSuperAlreadyCalledIfNotTdzHole::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndefinedOrNull_ptr(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfUndefinedOrNull::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi_ptr(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckInt32IsSmi::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex_ptr(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedObjectToIndex::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBoolean_ptr(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ToBoolean::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement_ptr(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedSmiIncrement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration_ptr(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckMapsWithMigration::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfReferenceEqual_ptr(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfReferenceEqual::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64_ptr(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NewConsString_ptr(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        NewConsString::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateUnsafeNumberOrOddballToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TruncateUnsafeNumberOrOddballToInt32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Return_ptr(
        this: *mut Self,
        node: *mut Return,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Return::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfRootConstant_ptr(
        this: *mut Self,
        node: *mut BranchIfRootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfRootConstant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise_ptr(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FulfillPromise::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNumber_ptr(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckNumber::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal_ptr(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreGlobal::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfJSReceiver_ptr(
        this: *mut Self,
        node: *mut BranchIfJSReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfJSReceiver::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ChangeInt32ToFloat64::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key_ptr(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MapPrototypeGetInt32Key::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericNegate_ptr(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericNegate::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric_ptr(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SetNamedGeneric::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32_ptr(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        UnsafeInt32ToUint32::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32ShiftRightLogical::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement_ptr(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        GenericDecrement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiToString_ptr(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SmiToString::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn_ptr(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ReduceInterruptBudgetForReturn::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric_ptr(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreInArrayLiteralGeneric::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLength_ptr(
        this: *mut Self,
        node: *mut StringLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StringLength::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable_ptr(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ThrowIfNotCallable::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadSignedIntTypedArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral_ptr(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CreateRegExpLiteral::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean_ptr(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        IntPtrToBoolean::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage_ptr(
        this: *mut Self,
        node: *mut SetPendingMessage,
        state: *const ProcessingState,
    ) -> ProcessResult {
        SetPendingMessage::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement_ptr(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TransitionAndStoreArrayElement::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Min_ptr(
        this: *mut Self,
        node: *mut Float64Min,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Float64Min::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedArrayElementWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreFixedArrayElementWithWriteBarrier::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength_ptr(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadTypedArrayLength::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedIndexConstant_ptr(
        this: *mut Self,
        node: *mut TaggedIndexConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        TaggedIndexConstant::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Int32BitwiseNot::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUint32Compare_ptr(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        BranchIfUint32Compare::SetValueLocationConstraints(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CheckedHoleyFloat64ToUint32::SetValueLocationConstraints(node);
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecompressedUseMarkingProcessor {
    pub _empty: u8,
}

impl DecompressedUseMarkingProcessor {
    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_83_c316f<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_83_09ef1<NodeT: Copy, const N: usize>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        VarargsNodeTMixin::<N, NodeTMixin<ValueNode, NodeT>, NodeT>::MarkTaggedInputsAsDecompressing(
            node as *mut VarargsNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT>,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_3d89::maglev_MarkTaggedInputsAsDecompressing_5357d(
            node as *mut FixedInputNodeTMixin_1_3d89,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_b1dd::maglev_MarkTaggedInputsAsDecompressing_576f6(
            node as *mut FixedInputNodeTMixin_1_b1dd,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_8a57::maglev_MarkTaggedInputsAsDecompressing_98f23(
            node as *mut FixedInputNodeTMixin_1_8a57,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertInt32(
        this: *mut Self,
        node: *mut AssertInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_b2c6::maglev_MarkTaggedInputsAsDecompressing_e1902(
            node as *mut FixedInputNodeTMixin_2_b2c6,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64(
        this: *mut Self,
        node: *mut AssertRangeFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ebba::maglev_MarkTaggedInputsAsDecompressing_80feb(
            node as *mut FixedInputNodeTMixin_1_ebba,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32(
        this: *mut Self,
        node: *mut AssertRangeInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_5b24::maglev_MarkTaggedInputsAsDecompressing_9f5a2(
            node as *mut FixedInputNodeTMixin_1_5b24,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(
        this: *mut Self,
        node: *mut AssumeMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_8a27::maglev_MarkTaggedInputsAsDecompressing_733f2(
            node as *mut FixedInputNodeTMixin_1_8a27,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeType(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        AssumeType::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_78e0::maglev_MarkTaggedInputsAsDecompressing_90946(
            node as *mut FixedInputNodeTMixin_2_78e0,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_966b::maglev_MarkTaggedInputsAsDecompressing_9ec9a(
            node as *mut FixedInputNodeTMixin_2_966b,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_6ea6::maglev_MarkTaggedInputsAsDecompressing_b25ed(
            node as *mut FixedInputNodeTMixin_1_6ea6,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64Compare(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_007d::maglev_MarkTaggedInputsAsDecompressing_83dc7(
            node as *mut FixedInputNodeTMixin_2_007d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_53f6::maglev_MarkTaggedInputsAsDecompressing_232bc(
            node as *mut FixedInputNodeTMixin_1_53f6,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_241d::maglev_MarkTaggedInputsAsDecompressing_e10df(
            node as *mut FixedInputNodeTMixin_1_241d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_7d92::maglev_MarkTaggedInputsAsDecompressing_1f447(
            node as *mut FixedInputNodeTMixin_1_7d92,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_cd74(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_3257::maglev_MarkTaggedInputsAsDecompressing_eaf6d(
            node as *mut FixedInputNodeTMixin_1_3257,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32BitwiseAndNonZero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_3567::maglev_MarkTaggedInputsAsDecompressing_42348(
            node as *mut FixedInputNodeTMixin_1_3567,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32Compare(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_0107::maglev_MarkTaggedInputsAsDecompressing_85f79(
            node as *mut FixedInputNodeTMixin_2_0107,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_676b::maglev_MarkTaggedInputsAsDecompressing_27b03(
            node as *mut FixedInputNodeTMixin_1_676b,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfIntPtrToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_8556::maglev_MarkTaggedInputsAsDecompressing_b7470(
            node as *mut FixedInputNodeTMixin_1_8556,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfJSReceiver(
        this: *mut Self,
        node: *mut BranchIfJSReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_c83b::maglev_MarkTaggedInputsAsDecompressing_c4e46(
            node as *mut FixedInputNodeTMixin_1_c83b,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1cab::maglev_MarkTaggedInputsAsDecompressing_8fe11(
            node as *mut FixedInputNodeTMixin_1_1cab,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfTypedArrayBounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_b45f::maglev_MarkTaggedInputsAsDecompressing_a7ca7(
            node as *mut FixedInputNodeTMixin_2_b45f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUint32Compare(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_78ef::maglev_MarkTaggedInputsAsDecompressing_248be(
            node as *mut FixedInputNodeTMixin_2_78ef,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndetectable(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_b4c8::maglev_MarkTaggedInputsAsDecompressing_17271(
            node as *mut FixedInputNodeTMixin_1_b4c8,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_699f::maglev_MarkTaggedInputsAsDecompressing_69624(
            node as *mut FixedInputNodeTMixin_1_699f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_1925(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_95d8::maglev_MarkTaggedInputsAsDecompressing_fb5e8(
            node as *mut FixedInputNodeTMixin_2_95d8,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallBuiltin::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CallWithArrayLike::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_834a::maglev_MarkTaggedInputsAsDecompressing_174e1(
            node as *mut FixedInputNodeTMixin_1_834a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1fc0::maglev_MarkTaggedInputsAsDecompressing_6d107(
            node as *mut FixedInputNodeTMixin_1_1fc0,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_4232::maglev_MarkTaggedInputsAsDecompressing_80620(
            node as *mut FixedInputNodeTMixin_1_4232,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1619::maglev_MarkTaggedInputsAsDecompressing_2391f(
            node as *mut FixedInputNodeTMixin_1_1619,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_fc7f::maglev_MarkTaggedInputsAsDecompressing_5e45f(
            node as *mut FixedInputNodeTMixin_1_fc7f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_5950::maglev_MarkTaggedInputsAsDecompressing_8104b(
            node as *mut FixedInputNodeTMixin_1_5950,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_b1f9::maglev_MarkTaggedInputsAsDecompressing_bc7a6(
            node as *mut FixedInputNodeTMixin_2_b1f9,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_c4a9::maglev_MarkTaggedInputsAsDecompressing_69663(
            node as *mut FixedInputNodeTMixin_2_c4a9,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_9c7d::maglev_MarkTaggedInputsAsDecompressing_6437a(
            node as *mut FixedInputNodeTMixin_1_9c7d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_056b::maglev_MarkTaggedInputsAsDecompressing_22316(
            node as *mut FixedInputNodeTMixin_1_056b,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_bdb9::maglev_MarkTaggedInputsAsDecompressing_0a991(
            node as *mut FixedInputNodeTMixin_1_bdb9,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_6755::maglev_MarkTaggedInputsAsDecompressing_baf94(
            node as *mut FixedInputNodeTMixin_1_6755,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_8eb4::maglev_MarkTaggedInputsAsDecompressing_63540(
            node as *mut FixedInputNodeTMixin_1_8eb4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_738c(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_4bab::maglev_MarkTaggedInputsAsDecompressing_f26ac(
            node as *mut FixedInputNodeTMixin_1_4bab,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_4c72::maglev_MarkTaggedInputsAsDecompressing_17483(
            node as *mut FixedInputNodeTMixin_1_4c72,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_d783::maglev_MarkTaggedInputsAsDecompressing_c35e3(
            node as *mut FixedInputNodeTMixin_1_d783,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_0288::maglev_MarkTaggedInputsAsDecompressing_59080(
            node as *mut FixedInputNodeTMixin_2_0288,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_e23a::maglev_MarkTaggedInputsAsDecompressing_d63bd(
            node as *mut FixedInputNodeTMixin_1_e23a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_dc06::maglev_MarkTaggedInputsAsDecompressing_cf553(
            node as *mut FixedInputNodeTMixin_1_dc06,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_cc8f::maglev_MarkTaggedInputsAsDecompressing_6cf14(
            node as *mut FixedInputNodeTMixin_2_cc8f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_662a::maglev_MarkTaggedInputsAsDecompressing_e71a4(
            node as *mut FixedInputNodeTMixin_1_662a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_bded::maglev_MarkTaggedInputsAsDecompressing_95b65(
            node as *mut FixedInputNodeTMixin_1_bded,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_6b05::maglev_MarkTaggedInputsAsDecompressing_31435(
            node as *mut FixedInputNodeTMixin_1_6b05,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_6df7::maglev_MarkTaggedInputsAsDecompressing_7b492(
            node as *mut FixedInputNodeTMixin_2_6df7,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_a8f0::maglev_MarkTaggedInputsAsDecompressing_c0599(
            node as *mut FixedInputNodeTMixin_1_a8f0,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_255a::maglev_MarkTaggedInputsAsDecompressing_ed46b(
            node as *mut FixedInputNodeTMixin_1_255a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole(
        this: *mut Self,
        node: *mut CheckNotHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_272e::maglev_MarkTaggedInputsAsDecompressing_8aaad(
            node as *mut FixedInputNodeTMixin_1_272e,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_6028::maglev_MarkTaggedInputsAsDecompressing_69e3a(
            node as *mut FixedInputNodeTMixin_1_6028,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_d008::maglev_MarkTaggedInputsAsDecompressing_89bed(
            node as *mut FixedInputNodeTMixin_1_d008,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckString(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_4b26::maglev_MarkTaggedInputsAsDecompressing_cbe5b(
            node as *mut FixedInputNodeTMixin_1_4b26,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_9715::maglev_MarkTaggedInputsAsDecompressing_d8d0f(
            node as *mut FixedInputNodeTMixin_1_9715,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1be9::maglev_MarkTaggedInputsAsDecompressing_c2b29(
            node as *mut FixedInputNodeTMixin_1_1be9,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_6b51::maglev_MarkTaggedInputsAsDecompressing_f3c14(
            node as *mut FixedInputNodeTMixin_1_6b51,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_7f6c::maglev_MarkTaggedInputsAsDecompressing_ed764(
            node as *mut FixedInputNodeTMixin_2_7f6c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_76bd::maglev_MarkTaggedInputsAsDecompressing_22f8b(
            node as *mut FixedInputNodeTMixin_1_76bd,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_c3ca::maglev_MarkTaggedInputsAsDecompressing_f880a(
            node as *mut FixedInputNodeTMixin_1_c3ca,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_f5bb::maglev_MarkTaggedInputsAsDecompressing_a1bb6(
            node as *mut FixedInputNodeTMixin_1_f5bb,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_48f3::maglev_MarkTaggedInputsAsDecompressing_82aa8(
            node as *mut FixedInputNodeTMixin_1_48f3,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_4185::maglev_MarkTaggedInputsAsDecompressing_d47a2(
            node as *mut FixedInputNodeTMixin_1_4185,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_5d74::maglev_MarkTaggedInputsAsDecompressing_ab090(
            node as *mut FixedInputNodeTMixin_1_5d74,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_cf83::maglev_MarkTaggedInputsAsDecompressing_12229(
            node as *mut FixedInputNodeTMixin_1_cf83,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_4957::maglev_MarkTaggedInputsAsDecompressing_52dbe(
            node as *mut FixedInputNodeTMixin_1_4957,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_466a::maglev_MarkTaggedInputsAsDecompressing_17141(
            node as *mut FixedInputNodeTMixin_1_466a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_7a69(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_d141::maglev_MarkTaggedInputsAsDecompressing_6adab(
            node as *mut FixedInputNodeTMixin_1_d141,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_c838::maglev_MarkTaggedInputsAsDecompressing_25314(
            node as *mut FixedInputNodeTMixin_1_c838,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_dcb3::maglev_MarkTaggedInputsAsDecompressing_bb746(
            node as *mut FixedInputNodeTMixin_1_dcb3,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1c47::maglev_MarkTaggedInputsAsDecompressing_00e9e(
            node as *mut FixedInputNodeTMixin_1_1c47,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_c8d6::maglev_MarkTaggedInputsAsDecompressing_40f75(
            node as *mut FixedInputNodeTMixin_1_c8d6,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_0de1::maglev_MarkTaggedInputsAsDecompressing_e4d12(
            node as *mut FixedInputNodeTMixin_1_0de1,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_d198::maglev_MarkTaggedInputsAsDecompressing_d5c8d(
            node as *mut FixedInputNodeTMixin_1_d198,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_55cb(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ffaf::maglev_MarkTaggedInputsAsDecompressing_4036c(
            node as *mut FixedInputNodeTMixin_1_ffaf,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ad58(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_0696::maglev_MarkTaggedInputsAsDecompressing_47a83(
            node as *mut FixedInputNodeTMixin_1_0696,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_9d83::maglev_MarkTaggedInputsAsDecompressing_a7e6e(
            node as *mut FixedInputNodeTMixin_1_9d83,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_25eb::maglev_MarkTaggedInputsAsDecompressing_e5e93(
            node as *mut FixedInputNodeTMixin_1_25eb,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_2281::maglev_MarkTaggedInputsAsDecompressing_1639e(
            node as *mut FixedInputNodeTMixin_1_2281,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_cf20::maglev_MarkTaggedInputsAsDecompressing_2a3e9(
            node as *mut FixedInputNodeTMixin_1_cf20,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_4d4a::maglev_MarkTaggedInputsAsDecompressing_b6857(
            node as *mut FixedInputNodeTMixin_1_4d4a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_85a8::maglev_MarkTaggedInputsAsDecompressing_dafaa(
            node as *mut FixedInputNodeTMixin_1_85a8,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_e356::maglev_MarkTaggedInputsAsDecompressing_9de94(
            node as *mut FixedInputNodeTMixin_1_e356,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_9fc7::maglev_MarkTaggedInputsAsDecompressing_2a3d6(
            node as *mut FixedInputNodeTMixin_1_9fc7,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_beb6::maglev_MarkTaggedInputsAsDecompressing_965b0(
            node as *mut FixedInputNodeTMixin_1_beb6,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_00b7::maglev_MarkTaggedInputsAsDecompressing_4b8ac(
            node as *mut FixedInputNodeTMixin_1_00b7,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_2918::maglev_MarkTaggedInputsAsDecompressing_21731(
            node as *mut FixedInputNodeTMixin_1_2918,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_f5e4::maglev_MarkTaggedInputsAsDecompressing_c4bd2(
            node as *mut FixedInputNodeTMixin_1_f5e4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_6190::maglev_MarkTaggedInputsAsDecompressing_792c4(
            node as *mut FixedInputNodeTMixin_1_6190,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_db24::maglev_MarkTaggedInputsAsDecompressing_8230a(
            node as *mut FixedInputNodeTMixin_1_db24,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_13cd::maglev_MarkTaggedInputsAsDecompressing_6d352(
            node as *mut FixedInputNodeTMixin_1_13cd,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_e135::maglev_MarkTaggedInputsAsDecompressing_1b38d(
            node as *mut FixedInputNodeTMixin_1_e135,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_5bed::maglev_MarkTaggedInputsAsDecompressing_d42da(
            node as *mut FixedInputNodeTMixin_1_5bed,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Dead(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        Dead::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_5_357d::maglev_MarkTaggedInputsAsDecompressing_27a10(
            node as *mut FixedInputNodeTMixin_5_357d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_0545::maglev_MarkTaggedInputsAsDecompressing_1c2d3(
            node as *mut FixedInputNodeTMixin_3_0545,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_08e9::maglev_MarkTaggedInputsAsDecompressing_fdeee(
            node as *mut FixedInputNodeTMixin_3_08e9,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_81c0::maglev_MarkTaggedInputsAsDecompressing_579c3(
            node as *mut FixedInputNodeTMixin_2_81c0,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_d30f::maglev_MarkTaggedInputsAsDecompressing_d683c(
            node as *mut FixedInputNodeTMixin_2_d30f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_81d5::maglev_MarkTaggedInputsAsDecompressing_e1817(
            node as *mut FixedInputNodeTMixin_1_81d5,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Abs(
        this: *mut Self,
        node: *mut Float64Abs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_cf8e::maglev_MarkTaggedInputsAsDecompressing_f976c(
            node as *mut FixedInputNodeTMixin_1_cf8e,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Add(
        this: *mut Self,
        node: *mut Float64Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_aab1::maglev_MarkTaggedInputsAsDecompressing_065e6(
            node as *mut FixedInputNodeTMixin_2_aab1,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Compare(
        this: *mut Self,
        node: *mut Float64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_37a7::maglev_MarkTaggedInputsAsDecompressing_c5d1b(
            node as *mut FixedInputNodeTMixin_2_37a7,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_f63e::maglev_MarkTaggedInputsAsDecompressing_5a80e(
            node as *mut FixedInputNodeTMixin_1_f63e,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Divide(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_cab1::maglev_MarkTaggedInputsAsDecompressing_93a33(
            node as *mut FixedInputNodeTMixin_2_cab1,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_7f18::maglev_MarkTaggedInputsAsDecompressing_ec964(
            node as *mut FixedInputNodeTMixin_2_7f18,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_9e94::maglev_MarkTaggedInputsAsDecompressing_526e9(
            node as *mut FixedInputNodeTMixin_2_9e94,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_793d::maglev_MarkTaggedInputsAsDecompressing_8dfe9(
            node as *mut FixedInputNodeTMixin_1_793d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Max(
        this: *mut Self,
        node: *mut Float64Max,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_aca4::maglev_MarkTaggedInputsAsDecompressing_5fbf2(
            node as *mut FixedInputNodeTMixin_2_aca4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Min(
        this: *mut Self,
        node: *mut Float64Min,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_c44e::maglev_MarkTaggedInputsAsDecompressing_213df(
            node as *mut FixedInputNodeTMixin_2_c44e,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus(
        this: *mut Self,
        node: *mut Float64Modulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_5035::maglev_MarkTaggedInputsAsDecompressing_abb6a(
            node as *mut FixedInputNodeTMixin_2_5035,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_fee4::maglev_MarkTaggedInputsAsDecompressing_f6567(
            node as *mut FixedInputNodeTMixin_2_fee4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Negate(
        this: *mut Self,
        node: *mut Float64Negate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ebc0::maglev_MarkTaggedInputsAsDecompressing_678ee(
            node as *mut FixedInputNodeTMixin_1_ebc0,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Round(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_e640::maglev_MarkTaggedInputsAsDecompressing_208e3(
            node as *mut FixedInputNodeTMixin_1_e640,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_f1d4::maglev_MarkTaggedInputsAsDecompressing_d59de(
            node as *mut FixedInputNodeTMixin_1_f1d4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue(
        this: *mut Self,
        node: *mut Float64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_4cc2::maglev_MarkTaggedInputsAsDecompressing_142d8(
            node as *mut FixedInputNodeTMixin_2_4cc2,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_eac7::maglev_MarkTaggedInputsAsDecompressing_a2420(
            node as *mut FixedInputNodeTMixin_2_eac7,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt(
        this: *mut Self,
        node: *mut Float64Sqrt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_01b1::maglev_MarkTaggedInputsAsDecompressing_06488(
            node as *mut FixedInputNodeTMixin_1_01b1,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_332c::maglev_MarkTaggedInputsAsDecompressing_c9735(
            node as *mut FixedInputNodeTMixin_2_332c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_bd84::maglev_MarkTaggedInputsAsDecompressing_7bc12(
            node as *mut FixedInputNodeTMixin_1_bd84,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_3c1b::maglev_MarkTaggedInputsAsDecompressing_494b2(
            node as *mut FixedInputNodeTMixin_1_3c1b,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_93dc::maglev_MarkTaggedInputsAsDecompressing_3f110(
            node as *mut FixedInputNodeTMixin_1_93dc,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ce0c::maglev_MarkTaggedInputsAsDecompressing_f968c(
            node as *mut FixedInputNodeTMixin_1_ce0c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ed9b::maglev_MarkTaggedInputsAsDecompressing_154fa(
            node as *mut FixedInputNodeTMixin_1_ed9b,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInNext(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_5_4cf4::maglev_MarkTaggedInputsAsDecompressing_eb486(
            node as *mut FixedInputNodeTMixin_5_4cf4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_5e7e::maglev_MarkTaggedInputsAsDecompressing_c209a(
            node as *mut FixedInputNodeTMixin_2_5e7e,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_ec87::maglev_MarkTaggedInputsAsDecompressing_eeaf6(
            node as *mut FixedInputNodeTMixin_2_ec87,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_8310::maglev_MarkTaggedInputsAsDecompressing_3c203(
            node as *mut FixedInputNodeTMixin_2_8310,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_be1d::maglev_MarkTaggedInputsAsDecompressing_73df6(
            node as *mut FixedInputNodeTMixin_2_be1d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_f53a::maglev_MarkTaggedInputsAsDecompressing_26ba5(
            node as *mut FixedInputNodeTMixin_2_f53a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_c0f4::maglev_MarkTaggedInputsAsDecompressing_a6aaf(
            node as *mut FixedInputNodeTMixin_1_c0f4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_2c6d::maglev_MarkTaggedInputsAsDecompressing_2c08b(
            node as *mut FixedInputNodeTMixin_2_2c6d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_4fdc::maglev_MarkTaggedInputsAsDecompressing_fccd3(
            node as *mut FixedInputNodeTMixin_2_4fdc,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ff01::maglev_MarkTaggedInputsAsDecompressing_8bfd7(
            node as *mut FixedInputNodeTMixin_1_ff01,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_50ad::maglev_MarkTaggedInputsAsDecompressing_cd588(
            node as *mut FixedInputNodeTMixin_2_50ad,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_e083::maglev_MarkTaggedInputsAsDecompressing_5c533(
            node as *mut FixedInputNodeTMixin_2_e083,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_efae::maglev_MarkTaggedInputsAsDecompressing_14447(
            node as *mut FixedInputNodeTMixin_2_efae,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_bbfa::maglev_MarkTaggedInputsAsDecompressing_85b0d(
            node as *mut FixedInputNodeTMixin_2_bbfa,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_dcef::maglev_MarkTaggedInputsAsDecompressing_fea0b(
            node as *mut FixedInputNodeTMixin_2_dcef,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_b91f::maglev_MarkTaggedInputsAsDecompressing_aebdd(
            node as *mut FixedInputNodeTMixin_1_b91f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_655c::maglev_MarkTaggedInputsAsDecompressing_a897f(
            node as *mut FixedInputNodeTMixin_2_655c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_5f38::maglev_MarkTaggedInputsAsDecompressing_fa9a6(
            node as *mut FixedInputNodeTMixin_2_5f38,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_a535::maglev_MarkTaggedInputsAsDecompressing_7aea7(
            node as *mut FixedInputNodeTMixin_2_a535,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_59d8::maglev_MarkTaggedInputsAsDecompressing_dc8b4(
            node as *mut FixedInputNodeTMixin_2_59d8,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_b541::maglev_MarkTaggedInputsAsDecompressing_3d53d(
            node as *mut FixedInputNodeTMixin_1_b541,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_d624::maglev_MarkTaggedInputsAsDecompressing_89d89(
            node as *mut FixedInputNodeTMixin_2_d624,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_870a::maglev_MarkTaggedInputsAsDecompressing_4a4de(
            node as *mut FixedInputNodeTMixin_2_870a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_db9f::maglev_MarkTaggedInputsAsDecompressing_61df0(
            node as *mut FixedInputNodeTMixin_2_db9f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_302c::maglev_MarkTaggedInputsAsDecompressing_2468c(
            node as *mut FixedInputNodeTMixin_2_302c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_cfc3::maglev_MarkTaggedInputsAsDecompressing_8b18b(
            node as *mut FixedInputNodeTMixin_2_cfc3,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetIterator(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_d17f::maglev_MarkTaggedInputsAsDecompressing_a8a40(
            node as *mut FixedInputNodeTMixin_2_d17f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_6a92::maglev_MarkTaggedInputsAsDecompressing_fe3cc(
            node as *mut FixedInputNodeTMixin_3_6a92,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_c4db::maglev_MarkTaggedInputsAsDecompressing_8e14c(
            node as *mut FixedInputNodeTMixin_1_c4db,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_3c72::maglev_MarkTaggedInputsAsDecompressing_67277(
            node as *mut FixedInputNodeTMixin_2_3c72,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_a035::maglev_MarkTaggedInputsAsDecompressing_81e70(
            node as *mut FixedInputNodeTMixin_1_a035,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_50b4::maglev_MarkTaggedInputsAsDecompressing_0abc9(
            node as *mut FixedInputNodeTMixin_1_50b4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_b7ba::maglev_MarkTaggedInputsAsDecompressing_f6cf2(
            node as *mut FixedInputNodeTMixin_1_b7ba,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1742::maglev_MarkTaggedInputsAsDecompressing_4033f(
            node as *mut FixedInputNodeTMixin_1_1742,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Add(
        this: *mut Self,
        node: *mut Int32Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_dc4d::maglev_MarkTaggedInputsAsDecompressing_06fd3(
            node as *mut FixedInputNodeTMixin_2_dc4d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_cdb6::maglev_MarkTaggedInputsAsDecompressing_cf89d(
            node as *mut FixedInputNodeTMixin_2_cdb6,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_27e8::maglev_MarkTaggedInputsAsDecompressing_1b3e1(
            node as *mut FixedInputNodeTMixin_2_27e8,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_7963::maglev_MarkTaggedInputsAsDecompressing_e6009(
            node as *mut FixedInputNodeTMixin_1_7963,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_2590::maglev_MarkTaggedInputsAsDecompressing_b1a2c(
            node as *mut FixedInputNodeTMixin_2_2590,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_9f7d::maglev_MarkTaggedInputsAsDecompressing_949a6(
            node as *mut FixedInputNodeTMixin_2_9f7d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Compare(
        this: *mut Self,
        node: *mut Int32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_8606::maglev_MarkTaggedInputsAsDecompressing_8cdac(
            node as *mut FixedInputNodeTMixin_2_8606,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_82d7::maglev_MarkTaggedInputsAsDecompressing_ee0c9(
            node as *mut FixedInputNodeTMixin_1_82d7,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement(
        this: *mut Self,
        node: *mut Int32Decrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_07fe::maglev_MarkTaggedInputsAsDecompressing_24e65(
            node as *mut FixedInputNodeTMixin_1_07fe,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1947::maglev_MarkTaggedInputsAsDecompressing_ac598(
            node as *mut FixedInputNodeTMixin_1_1947,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Divide(
        this: *mut Self,
        node: *mut Int32Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_51c0::maglev_MarkTaggedInputsAsDecompressing_4be49(
            node as *mut FixedInputNodeTMixin_2_51c0,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_712a::maglev_MarkTaggedInputsAsDecompressing_4719e(
            node as *mut FixedInputNodeTMixin_2_712a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Increment(
        this: *mut Self,
        node: *mut Int32Increment,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_f298::maglev_MarkTaggedInputsAsDecompressing_eb991(
            node as *mut FixedInputNodeTMixin_1_f298,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ff17::maglev_MarkTaggedInputsAsDecompressing_28938(
            node as *mut FixedInputNodeTMixin_1_ff17,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_0637::maglev_MarkTaggedInputsAsDecompressing_f822d(
            node as *mut FixedInputNodeTMixin_2_0637,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply(
        this: *mut Self,
        node: *mut Int32Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_9d39::maglev_MarkTaggedInputsAsDecompressing_9390f(
            node as *mut FixedInputNodeTMixin_2_9d39,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_5a2f::maglev_MarkTaggedInputsAsDecompressing_66fd5(
            node as *mut FixedInputNodeTMixin_2_5a2f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_d4df::maglev_MarkTaggedInputsAsDecompressing_f7160(
            node as *mut FixedInputNodeTMixin_2_d4df,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_8cca::maglev_MarkTaggedInputsAsDecompressing_3c9dc(
            node as *mut FixedInputNodeTMixin_1_8cca,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_b0fb::maglev_MarkTaggedInputsAsDecompressing_3d807(
            node as *mut FixedInputNodeTMixin_2_b0fb,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_a707::maglev_MarkTaggedInputsAsDecompressing_aab2f(
            node as *mut FixedInputNodeTMixin_2_a707,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_ab75::maglev_MarkTaggedInputsAsDecompressing_1cbff(
            node as *mut FixedInputNodeTMixin_2_ab75,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract(
        this: *mut Self,
        node: *mut Int32Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_55c4::maglev_MarkTaggedInputsAsDecompressing_2eec3(
            node as *mut FixedInputNodeTMixin_2_55c4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_a063::maglev_MarkTaggedInputsAsDecompressing_9023c(
            node as *mut FixedInputNodeTMixin_2_a063,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_2f73::maglev_MarkTaggedInputsAsDecompressing_cc616(
            node as *mut FixedInputNodeTMixin_1_2f73,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_6c19::maglev_MarkTaggedInputsAsDecompressing_5483d(
            node as *mut FixedInputNodeTMixin_1_6c19,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_03a1::maglev_MarkTaggedInputsAsDecompressing_9998e(
            node as *mut FixedInputNodeTMixin_1_03a1,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_9b74::maglev_MarkTaggedInputsAsDecompressing_5bd46(
            node as *mut FixedInputNodeTMixin_1_9b74,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_991e::maglev_MarkTaggedInputsAsDecompressing_98cbb(
            node as *mut FixedInputNodeTMixin_1_991e,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_d4bd::maglev_MarkTaggedInputsAsDecompressing_3f149(
            node as *mut FixedInputNodeTMixin_1_d4bd,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_f92f::maglev_MarkTaggedInputsAsDecompressing_a70ae(
            node as *mut FixedInputNodeTMixin_1_f92f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_8852::maglev_MarkTaggedInputsAsDecompressing_2003f(
            node as *mut FixedInputNodeTMixin_1_8852,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1c55::maglev_MarkTaggedInputsAsDecompressing_fdceb(
            node as *mut FixedInputNodeTMixin_1_1c55,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ee0c::maglev_MarkTaggedInputsAsDecompressing_41ece(
            node as *mut FixedInputNodeTMixin_1_ee0c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_0018::maglev_MarkTaggedInputsAsDecompressing_bcc50(
            node as *mut FixedInputNodeTMixin_3_0018,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_448d(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_7bb0::maglev_MarkTaggedInputsAsDecompressing_4f17b(
            node as *mut FixedInputNodeTMixin_1_7bb0,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_4_f29a::maglev_MarkTaggedInputsAsDecompressing_491af(
            node as *mut FixedInputNodeTMixin_4_f29a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_7fdc::maglev_MarkTaggedInputsAsDecompressing_d6c6f(
            node as *mut FixedInputNodeTMixin_2_7fdc,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_47a2::maglev_MarkTaggedInputsAsDecompressing_c153d(
            node as *mut FixedInputNodeTMixin_1_47a2,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_f401::maglev_MarkTaggedInputsAsDecompressing_54804(
            node as *mut FixedInputNodeTMixin_2_f401,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_a18b::maglev_MarkTaggedInputsAsDecompressing_b2a47(
            node as *mut FixedInputNodeTMixin_2_a18b,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1a6f::maglev_MarkTaggedInputsAsDecompressing_5b1bc(
            node as *mut FixedInputNodeTMixin_1_1a6f,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_c774::maglev_MarkTaggedInputsAsDecompressing_01e56(
            node as *mut FixedInputNodeTMixin_1_c774,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_86bc::maglev_MarkTaggedInputsAsDecompressing_6d44b(
            node as *mut FixedInputNodeTMixin_2_86bc,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32(
        this: *mut Self,
        node: *mut LoadInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1200::maglev_MarkTaggedInputsAsDecompressing_92bdb(
            node as *mut FixedInputNodeTMixin_1_1200,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_4_23c6::maglev_MarkTaggedInputsAsDecompressing_e6b45(
            node as *mut FixedInputNodeTMixin_4_23c6,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_5a2d::maglev_MarkTaggedInputsAsDecompressing_12fef(
            node as *mut FixedInputNodeTMixin_3_5a2d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_0d0c::maglev_MarkTaggedInputsAsDecompressing_68a6f(
            node as *mut FixedInputNodeTMixin_2_0d0c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_cb12(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_9cf8::maglev_MarkTaggedInputsAsDecompressing_34ef1(
            node as *mut FixedInputNodeTMixin_1_9cf8,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_d686::maglev_MarkTaggedInputsAsDecompressing_dbc86(
            node as *mut FixedInputNodeTMixin_2_d686,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_8ecb::maglev_MarkTaggedInputsAsDecompressing_22c90(
            node as *mut FixedInputNodeTMixin_1_8ecb,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        LoadTaggedFieldByFieldIndex::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_c634::maglev_MarkTaggedInputsAsDecompressing_58b37(
            node as *mut FixedInputNodeTMixin_1_c634,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_4_a4d1::maglev_MarkTaggedInputsAsDecompressing_a5050(
            node as *mut FixedInputNodeTMixin_4_a4d1,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_f773(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_0af2::maglev_MarkTaggedInputsAsDecompressing_b6859(
            node as *mut FixedInputNodeTMixin_1_0af2,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_9c3a::maglev_MarkTaggedInputsAsDecompressing_0632e(
            node as *mut FixedInputNodeTMixin_2_9c3a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LogicalNot(
        this: *mut Self,
        node: *mut LogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_996c::maglev_MarkTaggedInputsAsDecompressing_79de4(
            node as *mut FixedInputNodeTMixin_1_996c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_000a::maglev_MarkTaggedInputsAsDecompressing_bce32(
            node as *mut FixedInputNodeTMixin_2_000a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_6a60::maglev_MarkTaggedInputsAsDecompressing_4f3cc(
            node as *mut FixedInputNodeTMixin_2_6a60,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_4_e4c7::maglev_MarkTaggedInputsAsDecompressing_72e71(
            node as *mut FixedInputNodeTMixin_4_e4c7,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_3c75::maglev_MarkTaggedInputsAsDecompressing_18724(
            node as *mut FixedInputNodeTMixin_2_3c75,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NewConsString(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_f776::maglev_MarkTaggedInputsAsDecompressing_8da05(
            node as *mut FixedInputNodeTMixin_3_f776,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NumberToString(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_4626::maglev_MarkTaggedInputsAsDecompressing_e809c(
            node as *mut FixedInputNodeTMixin_1_4626,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_26fd::maglev_MarkTaggedInputsAsDecompressing_ab2e9(
            node as *mut FixedInputNodeTMixin_1_26fd,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument(
        this: *mut Self,
        node: *mut ProcessWasmArgument,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_84f5::maglev_MarkTaggedInputsAsDecompressing_5639e(
            node as *mut FixedInputNodeTMixin_1_84f5,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_d9b1::maglev_MarkTaggedInputsAsDecompressing_5e22d(
            node as *mut FixedInputNodeTMixin_1_d9b1,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_e75b::maglev_MarkTaggedInputsAsDecompressing_828fa(
            node as *mut FixedInputNodeTMixin_1_e75b,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Return(this: *mut Self, node: *mut Return, state: *const ProcessingState) -> ProcessResult {
        FixedInputNodeTMixin_1_TerminalControlNode_Return::maglev_MarkTaggedInputsAsDecompressing_56281(
            node as *mut FixedInputNodeTMixin_1_TerminalControlNode_Return,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ReturnedValue::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_a3be(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_d9f9::maglev_MarkTaggedInputsAsDecompressing_658cb(
            node as *mut FixedInputNodeTMixin_1_d9f9,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_4_9205::maglev_MarkTaggedInputsAsDecompressing_4500b(
            node as *mut FixedInputNodeTMixin_4_9205,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_0cf0::maglev_MarkTaggedInputsAsDecompressing_937b8(
            node as *mut FixedInputNodeTMixin_3_0cf0,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage(
        this: *mut Self,
        node: *mut SetPendingMessage,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_eba6::maglev_MarkTaggedInputsAsDecompressing_93cf1(
            node as *mut FixedInputNodeTMixin_1_eba6,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_5216::maglev_MarkTaggedInputsAsDecompressing_3b7f8(
            node as *mut FixedInputNodeTMixin_2_5216,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiToString(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_52ed::maglev_MarkTaggedInputsAsDecompressing_bb091(
            node as *mut FixedInputNodeTMixin_1_52ed,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreContextSlotWithWriteBarrier::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_17f9(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_5fdf::maglev_MarkTaggedInputsAsDecompressing_b0de2(
            node as *mut FixedInputNodeTMixin_2_5fdf,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_5_af98::maglev_MarkTaggedInputsAsDecompressing_601f8(
            node as *mut FixedInputNodeTMixin_5_af98,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_eca9::maglev_MarkTaggedInputsAsDecompressing_20c4a(
            node as *mut FixedInputNodeTMixin_3_eca9,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_6235(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_daf4::maglev_MarkTaggedInputsAsDecompressing_25e0e(
            node as *mut FixedInputNodeTMixin_3_daf4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_8f76(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_0d46::maglev_MarkTaggedInputsAsDecompressing_aa371(
            node as *mut FixedInputNodeTMixin_3_0d46,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_e9b4::maglev_MarkTaggedInputsAsDecompressing_2e652(
            node as *mut FixedInputNodeTMixin_3_e9b4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_89df::maglev_MarkTaggedInputsAsDecompressing_b6a3a(
            node as *mut FixedInputNodeTMixin_2_89df,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_853f(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_7db9::maglev_MarkTaggedInputsAsDecompressing_26137(
            node as *mut FixedInputNodeTMixin_3_7db9,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_45d1::maglev_MarkTaggedInputsAsDecompressing_d1f60(
            node as *mut FixedInputNodeTMixin_2_45d1,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_31a7::maglev_MarkTaggedInputsAsDecompressing_18815(
            node as *mut FixedInputNodeTMixin_2_31a7,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_6368::maglev_MarkTaggedInputsAsDecompressing_de405(
            node as *mut FixedInputNodeTMixin_2_6368,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_4_720a::maglev_MarkTaggedInputsAsDecompressing_6502f(
            node as *mut FixedInputNodeTMixin_4_720a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_f8a7::maglev_MarkTaggedInputsAsDecompressing_fc4f7(
            node as *mut FixedInputNodeTMixin_2_f8a7,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_a34a::maglev_MarkTaggedInputsAsDecompressing_239b0(
            node as *mut FixedInputNodeTMixin_2_a34a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_5_74f0::maglev_MarkTaggedInputsAsDecompressing_13b3f(
            node as *mut FixedInputNodeTMixin_5_74f0,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_b175(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_8edd::maglev_MarkTaggedInputsAsDecompressing_28f98(
            node as *mut FixedInputNodeTMixin_2_8edd,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_f47a::maglev_MarkTaggedInputsAsDecompressing_8b947(
            node as *mut FixedInputNodeTMixin_3_f47a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreMap(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_b043::maglev_MarkTaggedInputsAsDecompressing_9c23e(
            node as *mut FixedInputNodeTMixin_1_b043,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreSmiContextCell::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreTaggedFieldNoWriteBarrier::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreTaggedFieldWithWriteBarrier::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_a597(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        StoreTrustedPointerFieldWithWriteBarrier::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringAt(
        this: *mut Self,
        node: *mut StringAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_35e2::maglev_MarkTaggedInputsAsDecompressing_349d4(
            node as *mut FixedInputNodeTMixin_2_35e2,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringConcat(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_ff33::maglev_MarkTaggedInputsAsDecompressing_7c30a(
            node as *mut FixedInputNodeTMixin_2_ff33,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringEqual(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_1de4::maglev_MarkTaggedInputsAsDecompressing_d403a(
            node as *mut FixedInputNodeTMixin_2_1de4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_07d4::maglev_MarkTaggedInputsAsDecompressing_aa852(
            node as *mut FixedInputNodeTMixin_3_07d4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLength(
        this: *mut Self,
        node: *mut StringLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_5854::maglev_MarkTaggedInputsAsDecompressing_ea497(
            node as *mut FixedInputNodeTMixin_1_5854,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_4_fda4::maglev_MarkTaggedInputsAsDecompressing_c8d05(
            node as *mut FixedInputNodeTMixin_4_fda4,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSlice(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_8d2b::maglev_MarkTaggedInputsAsDecompressing_ec9a0(
            node as *mut FixedInputNodeTMixin_3_8d2b,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_5744::maglev_MarkTaggedInputsAsDecompressing_a3083(
            node as *mut FixedInputNodeTMixin_3_5744,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Switch(this: *mut Self, node: *mut Switch, state: *const ProcessingState) -> ProcessResult {
        FixedInputNodeTMixin_1_ConditionalControlNode_Switch::maglev_MarkTaggedInputsAsDecompressing_24489(
            node as *mut FixedInputNodeTMixin_1_ConditionalControlNode_Switch,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_8e36::maglev_MarkTaggedInputsAsDecompressing_c7caa(
            node as *mut FixedInputNodeTMixin_1_8e36,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_709d::maglev_MarkTaggedInputsAsDecompressing_8f074(
            node as *mut FixedInputNodeTMixin_3_709d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_4062::maglev_MarkTaggedInputsAsDecompressing_74049(
            node as *mut FixedInputNodeTMixin_1_4062,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable(
        this: *mut Self,
        node: *mut TestUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ef96::maglev_MarkTaggedInputsAsDecompressing_16a6a(
            node as *mut FixedInputNodeTMixin_1_ef96,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        Throw::MarkTaggedInputsAsDecompressing(node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_050c::maglev_MarkTaggedInputsAsDecompressing_580f2(
            node as *mut FixedInputNodeTMixin_1_050c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_22b5::maglev_MarkTaggedInputsAsDecompressing_1ce91(
            node as *mut FixedInputNodeTMixin_2_22b5,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_0e6d::maglev_MarkTaggedInputsAsDecompressing_f13eb(
            node as *mut FixedInputNodeTMixin_1_0e6d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_8785(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_5a42::maglev_MarkTaggedInputsAsDecompressing_56261(
            node as *mut FixedInputNodeTMixin_1_5a42,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_7314::maglev_MarkTaggedInputsAsDecompressing_e6ea8(
            node as *mut FixedInputNodeTMixin_1_7314,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_710d::maglev_MarkTaggedInputsAsDecompressing_2a8cb(
            node as *mut FixedInputNodeTMixin_1_710d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_0b1a::maglev_MarkTaggedInputsAsDecompressing_c6bbe(
            node as *mut FixedInputNodeTMixin_1_0b1a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        FixedInputNodeTMixin_2_498a::maglev_MarkTaggedInputsAsDecompressing_9c655(
            node as *mut FixedInputNodeTMixin_2_498a,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_e5c1::maglev_MarkTaggedInputsAsDecompressing_9f3a2(
            node as *mut FixedInputNodeTMixin_1_e5c1,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToObject(
        this: *mut Self,
        node: *mut ToObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_2bfb::maglev_MarkTaggedInputsAsDecompressing_4e5db(
            node as *mut FixedInputNodeTMixin_2_2bfb,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToString(
        this: *mut Self,
        node: *mut ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_0839::maglev_MarkTaggedInputsAsDecompressing_ae629(
            node as *mut FixedInputNodeTMixin_2_0839,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_10f7::maglev_MarkTaggedInputsAsDecompressing_cfbcb(
            node as *mut FixedInputNodeTMixin_3_10f7,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_3dc3::maglev_MarkTaggedInputsAsDecompressing_07595(
            node as *mut FixedInputNodeTMixin_2_3dc3,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_9b2d::maglev_MarkTaggedInputsAsDecompressing_2dfee(
            node as *mut FixedInputNodeTMixin_2_9b2d,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_6baf(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_b540::maglev_MarkTaggedInputsAsDecompressing_c2990(
            node as *mut FixedInputNodeTMixin_1_b540,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_7f78(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_e559::maglev_MarkTaggedInputsAsDecompressing_af391(
            node as *mut FixedInputNodeTMixin_1_e559,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_8050::maglev_MarkTaggedInputsAsDecompressing_d47a8(
            node as *mut FixedInputNodeTMixin_1_8050,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_f469::maglev_MarkTaggedInputsAsDecompressing_891a6(
            node as *mut FixedInputNodeTMixin_1_f469,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_e006(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_1872::maglev_MarkTaggedInputsAsDecompressing_ea2e1(
            node as *mut FixedInputNodeTMixin_1_1872,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_f5b5::maglev_MarkTaggedInputsAsDecompressing_d283e(
            node as *mut FixedInputNodeTMixin_1_f5b5,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_c37c::maglev_MarkTaggedInputsAsDecompressing_ac894(
            node as *mut FixedInputNodeTMixin_1_c37c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_d9a4(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_fae6::maglev_MarkTaggedInputsAsDecompressing_0300a(
            node as *mut FixedInputNodeTMixin_1_fae6,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_216c(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_5e87::maglev_MarkTaggedInputsAsDecompressing_e4c44(
            node as *mut FixedInputNodeTMixin_1_5e87,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert(
        this: *mut Self,
        node: *mut TurbofanStaticAssert,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_86fb::maglev_MarkTaggedInputsAsDecompressing_383aa(
            node as *mut FixedInputNodeTMixin_1_86fb,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_0626::maglev_MarkTaggedInputsAsDecompressing_0fba2(
            node as *mut FixedInputNodeTMixin_1_0626,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ac14::maglev_MarkTaggedInputsAsDecompressing_75b7e(
            node as *mut FixedInputNodeTMixin_1_ac14,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_918e::maglev_MarkTaggedInputsAsDecompressing_3ec97(
            node as *mut FixedInputNodeTMixin_1_918e,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ce16::maglev_MarkTaggedInputsAsDecompressing_31ccc(
            node as *mut FixedInputNodeTMixin_1_ce16,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_d943::maglev_MarkTaggedInputsAsDecompressing_44ab1(
            node as *mut FixedInputNodeTMixin_1_d943,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_17e1::maglev_MarkTaggedInputsAsDecompressing_8ede7(
            node as *mut FixedInputNodeTMixin_1_17e1,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ef71::maglev_MarkTaggedInputsAsDecompressing_ca853(
            node as *mut FixedInputNodeTMixin_1_ef71,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_cce6::maglev_MarkTaggedInputsAsDecompressing_55a57(
            node as *mut FixedInputNodeTMixin_1_cce6,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_318b(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_6bb8::maglev_MarkTaggedInputsAsDecompressing_2ed39(
            node as *mut FixedInputNodeTMixin_1_6bb8,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_ba65::maglev_MarkTaggedInputsAsDecompressing_ef606(
            node as *mut FixedInputNodeTMixin_1_ba65,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_055e::maglev_MarkTaggedInputsAsDecompressing_edf19(
            node as *mut FixedInputNodeTMixin_1_055e,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_3bd5::maglev_MarkTaggedInputsAsDecompressing_edfad(
            node as *mut FixedInputNodeTMixin_1_3bd5,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_2382::maglev_MarkTaggedInputsAsDecompressing_04375(
            node as *mut FixedInputNodeTMixin_1_2382,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_86a9::maglev_MarkTaggedInputsAsDecompressing_8fbc2(
            node as *mut FixedInputNodeTMixin_1_86a9,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_0ff5::maglev_MarkTaggedInputsAsDecompressing_dd0f9(
            node as *mut FixedInputNodeTMixin_1_0ff5,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper(
        this: *mut Self,
        node: *mut UnwrapStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_1_8633::maglev_MarkTaggedInputsAsDecompressing_5a777(
            node as *mut FixedInputNodeTMixin_1_8633,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_3_6a5c::maglev_MarkTaggedInputsAsDecompressing_80f5d(
            node as *mut FixedInputNodeTMixin_3_6a5c,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        FixedInputNodeTMixin_2_a0ed::maglev_MarkTaggedInputsAsDecompressing_acfb7(
            node as *mut FixedInputNodeTMixin_2_a0ed,
        );
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaxCallDepthProcessor {
    pub max_call_stack_args_: i32,
    pub max_deopted_stack_size_: i32,
    /// Optimize UpdateMaxDeoptedStackSize to not re-calculate if it sees the same
    /// compilation unit multiple times in a row.
    pub last_seen_unit_: *const MaglevCompilationUnit,
}

impl MaxCallDepthProcessor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            max_call_stack_args_: 0,
            max_deopted_stack_size_: 0,
            last_seen_unit_: std::ptr::null::<MaglevCompilationUnit>(),
        }
    }

    #[inline]
    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        Graph::set_max_call_stack_args(graph, (*this).max_call_stack_args_ as u32);
        Graph::set_max_deopted_stack_size(graph, (*this).max_deopted_stack_size_ as u32);
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Abort(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        let node_stack_args = Abort::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = AllocateElementsArray::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock(
        this: *mut Self,
        node: *mut AllocationBlock,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = AllocationBlock::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = ArgumentsElements::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_107_1b7bf<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_107_9c84b<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = BigIntBinaryOperation::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = BigIntCompare::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = BigIntNegate::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = BuiltinStringFromCharCode::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_0625(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = BuiltinStringPrototypeCharCodeOrCodePointAt::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Call(this: *mut Self, node: *mut Call, state: *const ProcessingState) -> ProcessResult {
        let node_stack_args = Call::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CallBuiltin::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs(
        this: *mut Self,
        node: *mut CallForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CallForwardVarargs::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CallKnownApiFunction::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = CallKnownBuiltin::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = CallKnownJSFunction::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallRuntime(
        this: *mut Self,
        node: *mut CallRuntime,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CallRuntime::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallSelf(
        this: *mut Self,
        node: *mut CallSelf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CallSelf::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CallWithArrayLike::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread(
        this: *mut Self,
        node: *mut CallWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CallWithSpread::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = CheckDerivedConstructResult::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = CheckHomomorphicMap::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CheckMaglevType::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = CheckMapsWithMigration::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = CheckMapsWithMigrationAndDeopt::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = CheckValueEqualsString::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = CheckedObjectToIndex::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Construct(
        this: *mut Self,
        node: *mut Construct,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = Construct::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = ConstructForwardVarargs::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = ConstructWithSpread::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = ConvertReceiver::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CreateArrayLiteral::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CreateClosure::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CreateFunctionContext::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CreateObjectLiteral::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CreateRegExpLiteral::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CreateShallowArrayLiteral::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = CreateShallowObjectLiteral::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = DefineKeyedOwnGeneric::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = DefineNamedOwnGeneric::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = DeleteProperty::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = EnsureWritableFastElements::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = ExtendPropertiesBackingStore::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = FastCreateClosure::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = Float64Exponentiate::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = Float64Ieee754Binary::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = Float64Ieee754Unary::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = Float64ToString::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = Float64ToTagged::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInNext(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = ForInNext::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = ForInPrepare::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = FulfillPromise::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = FunctionEntryStackCheck::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore(
        this: *mut Self,
        node: *mut GeneratorStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = GeneratorStore::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericAdd::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericBitwiseAnd::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericBitwiseNot::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericBitwiseOr::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericBitwiseXor::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericDecrement::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericDivide::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericEqual::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericExponentiate::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericGreaterThan::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericGreaterThanOrEqual::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericIncrement::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericLessThan::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericLessThanOrEqual::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericModulus::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericMultiply::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericNegate::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericShiftLeft::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericShiftRight::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericShiftRightLogical::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericStrictEqual::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GenericSubtract::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetIterator(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GetIterator::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GetKeyedGeneric::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = GetTemplateObject::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = HandleNoHeapWritesInterrupt::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = HasInPrototypeChain::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = HoleyFloat64ToTagged::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = Int32ToNumber::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = Int32ToString::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = IntPtrToNumber::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = LoadContextSlot::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = LoadDictionaryField::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = LoadGlobal::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = LoadNamedFromSuperGeneric::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = LoadNamedGeneric::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = LoadTaggedFieldByFieldIndex::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = MajorGCForCompilerTesting::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = MapPrototypeGet::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = MaybeGrowFastElements::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = MigrateMapIfNeeded::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NumberToString(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = NumberToString::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = ObjectIsArray::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = ReduceInterruptBudgetForLoop::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = ReduceInterruptBudgetForReturn::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = ReturnedValue::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = SetKeyedGeneric::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = SetNamedGeneric::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = SetPrototypeHas::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiToString(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = SmiToString::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = StoreContextSlotWithWriteBarrier::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_f6fe(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = StoreFixedArrayElementNoWriteBarrier::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_db7c(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = StoreFixedArrayElementWithWriteBarrier::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = StoreGlobal::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = StoreInArrayLiteralGeneric::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreMap(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = StoreMap::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = StoreSmiContextCell::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = StoreTaggedFieldNoWriteBarrier::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = StoreTaggedFieldWithWriteBarrier::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_d6c3(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = StoreTrustedPointerFieldWithWriteBarrier::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringAt(
        this: *mut Self,
        node: *mut StringAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = StringAt::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringConcat(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = StringConcat::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringEqual(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = StringEqual::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = StringIndexOf::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = StringLocaleCompareIntl::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSlice(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = StringSlice::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = StringSubstring::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = TestInstanceOf::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        let node_stack_args = Throw::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = ThrowIfNotCallable::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = ThrowIfNotSuperConstructor::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = ThrowReferenceErrorIfTdzHole::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_4b78(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = ThrowSuperAlreadyCalledIfNotTdzHole::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = ThrowSuperNotCalledIfTdzHole::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        let node_stack_args = ToName::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = ToNumberOrNumeric::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToObject(
        this: *mut Self,
        node: *mut ToObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = ToObject::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToString(
        this: *mut Self,
        node: *mut ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = ToString::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = TransitionAndStoreArrayElement::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = TransitionElementsKind::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = TransitionElementsKindOrCheckMap::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        Self::UpdateMaxDeoptedStackSize(this, NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut node_stack_args = Uint32ToNumber::MaxCallStackArgs(node);
        // Pessimistically assume that we'll push all registers in deferred
        // calls.
        node_stack_args =
            node_stack_args.wrapping_add(kAllocatableGeneralRegisterCount + kAllocatableDoubleRegisterCount);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let node_stack_args = WeakMapPrototypeGet::MaxCallStackArgs(node);
        (*this).max_call_stack_args_ = (*this).max_call_stack_args_.max(node_stack_args);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UpdateMaxDeoptedStackSize(this: *mut Self, deopt_info: *mut DeoptInfo) {
        let mut deopt_frame = DeoptInfo::top_frame(deopt_info) as *const DeoptFrame;
        if DeoptFrame::type_(deopt_frame) == deopt_frame_frame_type::kInterpretedFrame {
            if InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_const(deopt_frame)) == (*this).last_seen_unit_ {
                return;
            }
            (*this).last_seen_unit_ = InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted_const(deopt_frame));
        }
        let mut frame_size: i32 = 0;
        loop {
            if DeoptFrame::type_(deopt_frame) == deopt_frame_frame_type::kInterpretedFrame {
                // Include the maximum outgoing arguments of each parent frame in the
                // deopt chain, which may be larger at another call site in that parent
                // frame than at the current inlined call site.
                frame_size = frame_size.max(
                    (MaglevCompilationUnit::max_arguments(InterpretedDeoptFrame::unit(
                        DeoptFrame::as_interpreted_const(deopt_frame),
                    )) as i32)
                        .wrapping_mul(kSystemPointerSize),
                );
            }
            frame_size = frame_size.wrapping_add(Self::ConservativeFrameSize(this, deopt_frame));
            deopt_frame = DeoptFrame::parent_const(deopt_frame);
            if deopt_frame.is_null() {
                break;
            }
        }
        (*this).max_deopted_stack_size_ = frame_size.max((*this).max_deopted_stack_size_);
    }

    #[inline]
    pub unsafe fn ConservativeFrameSize(this: *mut Self, deopt_frame: *const DeoptFrame) -> i32 {
        match DeoptFrame::type_(deopt_frame) {
            deopt_frame_frame_type::kInterpretedFrame => {
                let info = UnoptimizedFrameInfo::Conservative(
                    MaglevCompilationUnit::parameter_count(InterpretedDeoptFrame::unit(
                        DeoptFrame::as_interpreted_const(deopt_frame),
                    )) as i32,
                    MaglevCompilationUnit::register_count(InterpretedDeoptFrame::unit(
                        DeoptFrame::as_interpreted_const(deopt_frame),
                    )),
                );
                return info.frame_size_in_bytes() as i32;
            }
            deopt_frame_frame_type::kConstructInvokeStubFrame => {
                return FastConstructStubFrameInfo::Conservative().frame_size_in_bytes() as i32;
            }
            deopt_frame_frame_type::kInlinedArgumentsFrame => {
                return (InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments_const(deopt_frame))
                    .size()
                    .wrapping_sub(MaglevCompilationUnit::parameter_count(InlinedArgumentsDeoptFrame::unit(
                        DeoptFrame::as_inlined_arguments_const(deopt_frame),
                    )) as usize) as i32)
                    .wrapping_mul(kSystemPointerSize)
                    .max(0);
            }
            deopt_frame_frame_type::kBuiltinContinuationFrame => {
                // PC + FP + Closure + Params + Context
                let frame = DeoptFrame::as_builtin_continuation_const(deopt_frame);
                let info = BuiltinContinuationFrameInfo::Conservative(
                    BuiltinContinuationDeoptFrame::translation_height(frame),
                    &Builtins::CallInterfaceDescriptorFor(*BuiltinContinuationDeoptFrame::builtin_id(frame)),
                    RegisterConfiguration::Default_(),
                );
                return BuiltinContinuationFrameInfo::frame_size_in_bytes(&raw const info) as i32;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessor {
    pub compilation_info_: *mut MaglevCompilationInfo,
    pub regalloc_block_info_: *mut RegallocBlockInfo,
    pub loop_used_nodes_: vector_LoopUsedNodes,
    pub next_node_id_: u32,
}

impl rt::Destroy for LiveRangeAndNextUseProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveRangeAndNextUseProcessor) { LiveRangeAndNextUseProcessor::dtor(this) }
}

impl LiveRangeAndNextUseProcessor {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            compilation_info_: (*p1).compilation_info_,
            regalloc_block_info_: (*p1).regalloc_block_info_,
            loop_used_nodes_: vector_LoopUsedNodes::__Cr_new_T_8c437(&raw mut (*p1).loop_used_nodes_),
            next_node_id_: (*p1).next_node_id_,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_LoopUsedNodes::__Cr_dtor_425f8(&raw mut (*this).loop_used_nodes_); }

    #[inline]
    pub unsafe fn new_MaglevCompilationInfo_ptr(
        compilation_info: *mut MaglevCompilationInfo,
        graph: *mut Graph,
        regalloc_block_info: *mut RegallocBlockInfo,
    ) -> Self {
        Self {
            compilation_info_: compilation_info,
            regalloc_block_info_: regalloc_block_info,
            loop_used_nodes_: vector_LoopUsedNodes::new(),
            next_node_id_: kFirstValidNodeId,
        }
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        if !BasicBlock::has_state(block) {
            return block_process_result::kContinue;
        }
        if MergePointInterpreterFrameState::is_loop(BasicBlock::state(block)) {
            {
                rt::temp!(t_1, LiveRangeAndNextUseProcessor_LoopUsedNodes);
                let v_2 = t_1.p();
                map_ValueNode_ptr_NodeUse::ctor(&raw mut (*v_2).used_nodes);
                (*v_2).first_call = kInvalidNodeId;
                (*v_2).last_call = kInvalidNodeId;
                (*v_2).header = block;
                vector_LoopUsedNodes::push_back_LoopUsedNodes_ref(&raw mut (*this).loop_used_nodes_, t_1.live());
            }
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Abort(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<TerminalControlNode, Abort>::maglev_properties_const_877b1(
                node as *const NodeTMixin<TerminalControlNode, Abort>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Abort>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b9d8::maglev_properties_const_f4005(node as *const NodeTMixin_b9d8)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<AllocateElementsArray>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock(
        this: *mut Self,
        node: *mut AllocationBlock,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_5c9c::maglev_properties_const_82b11(node as *const NodeTMixin_5c9c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<AllocationBlock>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_fa88::maglev_properties_const_6acc5(node as *const NodeTMixin_fa88)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ArgumentsElements>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength(
        this: *mut Self,
        node: *mut ArgumentsLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_bca3::maglev_properties_const_1ba00(node as *const NodeTMixin_bca3)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ArgumentsLength>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_874e::maglev_properties_const_74a82(node as *const NodeTMixin_874e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<AssertEscapeAnalysisElided>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_215_1baf9<NodeT: Copy, T: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<T, NodeT>::maglev_properties_const_23d41(node as *const NodeTMixin<T, NodeT>)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<NodeT>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_215_5d205<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<NodeTMixin<ValueNode, NodeT>, NodeT>::maglev_properties_const_23d41(
                node as *const NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<NodeT>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27<NodeT: Copy>(
        this: *mut Self,
        mut node: *mut NodeT,
        state: *const ProcessingState,
    ) {
        let mut loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::AssignInputs).
        NodeBase::ForAllInputsInRegallocAssignmentOrder::<NodeT>(
            node as *mut NodeBase,
            &mut LiveRangeAndNextUseProcessor_MarkInputUses_Lambda::<NodeT> {
                this_: this,
                node: &raw mut node,
                loop_used_nodes: &raw mut loop_used_nodes,
            },
        );
    }

    #[inline]
    pub unsafe fn maglev_MarkInputUses_T_ProcessingState_ref_230_cd201<NodeT: Copy>(
        this: *mut Self,
        mut node: *mut NodeT,
        state: *const ProcessingState,
    ) {
        let mut loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::AssignInputs).
        NodeBase::ForAllInputsInRegallocAssignmentOrder::<NodeT>(
            node as *mut NodeBase,
            &mut LiveRangeAndNextUseProcessor_MarkInputUses_Lambda::<NodeT> {
                this_: this,
                node: &raw mut node,
                loop_used_nodes: &raw mut loop_used_nodes,
            },
        );
        Self::MarkCheckpointNodes_EagerDeoptInfo(
            this,
            node as *mut NodeBase,
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            loop_used_nodes,
            state,
        );
    }

    #[inline]
    pub unsafe fn maglev_MarkInputUses_T_ProcessingState_ref_230_8ca55<NodeT: Copy>(
        this: *mut Self,
        mut node: *mut NodeT,
        state: *const ProcessingState,
    ) {
        let mut loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::AssignInputs).
        NodeBase::ForAllInputsInRegallocAssignmentOrder::<NodeT>(
            node as *mut NodeBase,
            &mut LiveRangeAndNextUseProcessor_MarkInputUses_Lambda::<NodeT> {
                this_: this,
                node: &raw mut node,
                loop_used_nodes: &raw mut loop_used_nodes,
            },
        );
        Self::MarkCheckpointNodes_EagerDeoptInfo(
            this,
            node as *mut NodeBase,
            NodeBase::eager_deopt_info(node as *mut NodeBase),
            loop_used_nodes,
            state,
        );
        Self::MarkCheckpointNodes_LazyDeoptInfo(
            this,
            node as *mut NodeBase,
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            loop_used_nodes,
            state,
        );
    }

    #[inline]
    pub unsafe fn maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29<NodeT: Copy>(
        this: *mut Self,
        mut node: *mut NodeT,
        state: *const ProcessingState,
    ) {
        let mut loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::AssignInputs).
        NodeBase::ForAllInputsInRegallocAssignmentOrder::<NodeT>(
            node as *mut NodeBase,
            &mut LiveRangeAndNextUseProcessor_MarkInputUses_Lambda::<NodeT> {
                this_: this,
                node: &raw mut node,
                loop_used_nodes: &raw mut loop_used_nodes,
            },
        );
        Self::MarkCheckpointNodes_LazyDeoptInfo(
            this,
            node as *mut NodeBase,
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
            loop_used_nodes,
            state,
        );
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(
        this: *mut Self,
        node: *mut AssumeMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e1a5::maglev_properties_const_560e1(node as *const NodeTMixin_e1a5)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<AssumeMap>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeType(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<Node, AssumeType>::maglev_properties_const_6b42f(
                node as *const NodeTMixin<Node, AssumeType>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<AssumeType>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b0ea::maglev_properties_const_d2c2c(node as *const NodeTMixin_b0ea)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_8ca55::<BigIntBinaryOperation>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_59cc::maglev_properties_const_d49b9(node as *const NodeTMixin_59cc)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<BigIntCompare>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d1a7::maglev_properties_const_e2623(node as *const NodeTMixin_d1a7)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<BigIntNegate>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1a77::maglev_properties_const_5a0a9(node as *const NodeTMixin_1a77)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<BuiltinStringFromCharCode>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_329d(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_967e::maglev_properties_const_748d5(node as *const NodeTMixin_967e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<BuiltinStringPrototypeCharCodeOrCodePointAt>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Call(this: *mut Self, node: *mut Call, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_NodeTMixin_ValueNode_Call_Call::maglev_properties_const_6a2b1(
                node as *const NodeTMixin_NodeTMixin_ValueNode_Call_Call,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_8ca55::<Call>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_16ea::maglev_properties_const_579be(node as *const NodeTMixin_16ea)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CallBuiltin>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs(
        this: *mut Self,
        node: *mut CallForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a6f9::maglev_properties_const_28719(node as *const NodeTMixin_a6f9)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CallForwardVarargs>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a393::maglev_properties_const_b91f3(node as *const NodeTMixin_a393)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CallKnownApiFunction>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7c52::maglev_properties_const_12a9b(node as *const NodeTMixin_7c52)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_8ca55::<CallKnownBuiltin>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_8185::maglev_properties_const_f14ee(node as *const NodeTMixin_8185)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CallKnownJSFunction>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallRuntime(
        this: *mut Self,
        node: *mut CallRuntime,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_bc03::maglev_properties_const_1005a(node as *const NodeTMixin_bc03)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CallRuntime>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallSelf(
        this: *mut Self,
        node: *mut CallSelf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_fa1b::maglev_properties_const_280d6(node as *const NodeTMixin_fa1b)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CallSelf>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1ae3::maglev_properties_const_da44f(node as *const NodeTMixin_1ae3)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CallWithArrayLike>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread(
        this: *mut Self,
        node: *mut CallWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_70aa::maglev_properties_const_2cda4(node as *const NodeTMixin_70aa)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CallWithSpread>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4922::maglev_properties_const_9517e(node as *const NodeTMixin_4922)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ChangeFloat64ToHoleyFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1007::maglev_properties_const_6b325(node as *const NodeTMixin_1007)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ChangeInt32ToFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7de0::maglev_properties_const_785fc(node as *const NodeTMixin_7de0)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ChangeInt32ToHoleyFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0faa::maglev_properties_const_e55cd(node as *const NodeTMixin_0faa)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ChangeIntPtrToFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e095::maglev_properties_const_bcc54(node as *const NodeTMixin_e095)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ChangeUint32ToFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7fd2::maglev_properties_const_96978(node as *const NodeTMixin_7fd2)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ChangeUint32ToHoleyFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_82ea::maglev_properties_const_cd9e5(node as *const NodeTMixin_82ea)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckCacheIndicesNotCleared>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_cfc7::maglev_properties_const_bba42(node as *const NodeTMixin_cfc7)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CheckDerivedConstructResult>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6e74::maglev_properties_const_d96ca(node as *const NodeTMixin_6e74)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckDetectableCallable>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0f03::maglev_properties_const_061aa(node as *const NodeTMixin_0f03)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckDynamicValue>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ddc7::maglev_properties_const_a89b9(node as *const NodeTMixin_ddc7)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckFloat64IsSmi>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1b3a::maglev_properties_const_297c4(node as *const NodeTMixin_1b3a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckFloat64SameValue>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject(
        this: *mut Self,
        node: *mut CheckHeapObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_12dd::maglev_properties_const_32eb4(node as *const NodeTMixin_12dd)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckHeapObject>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_428c::maglev_properties_const_3632f(node as *const NodeTMixin_428c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckHoleyFloat64IsSmi>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_3348(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_2d3e::maglev_properties_const_5acce(node as *const NodeTMixin_2d3e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckHoleyFloat64NotHoleOrUndefined>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a4aa::maglev_properties_const_473bf(node as *const NodeTMixin_a4aa)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckHomomorphicMap>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a6c1::maglev_properties_const_d8dc0(node as *const NodeTMixin_a6c1)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckInstanceType>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_11b9::maglev_properties_const_bdea8(node as *const NodeTMixin_11b9)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckInt32Condition>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_bd50::maglev_properties_const_ec5d7(node as *const NodeTMixin_bd50)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckInt32IsSmi>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b841::maglev_properties_const_2fea6(node as *const NodeTMixin_b841)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckIntPtrIsSmi>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d122::maglev_properties_const_1f4e0(node as *const NodeTMixin_d122)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckJSDataViewBounds>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_01ac::maglev_properties_const_1962e(node as *const NodeTMixin_01ac)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckJSReceiverOrNullOrUndefined>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4ae2::maglev_properties_const_b50e1(node as *const NodeTMixin_4ae2)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<CheckMaglevType>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7b30::maglev_properties_const_f02cd(node as *const NodeTMixin_7b30)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckMaps>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_3b83::maglev_properties_const_2e93d(node as *const NodeTMixin_3b83)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckMapsWithAlreadyLoadedMap>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e09c::maglev_properties_const_9d6b7(node as *const NodeTMixin_e09c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckMapsWithMigration>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_9c4e::maglev_properties_const_c33b1(node as *const NodeTMixin_9c4e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckMapsWithMigrationAndDeopt>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole(
        this: *mut Self,
        node: *mut CheckNotHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a9ac::maglev_properties_const_75b68(node as *const NodeTMixin_a9ac)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckNotHole>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1c09::maglev_properties_const_5c88c(node as *const NodeTMixin_1c09)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckNotUndefined>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_106f::maglev_properties_const_a4217(node as *const NodeTMixin_106f)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckNumber>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_5f6b::maglev_properties_const_ff447(node as *const NodeTMixin_5f6b)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckSmi>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckString(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_fec1::maglev_properties_const_d5067(node as *const NodeTMixin_fec1)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckString>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c7ea::maglev_properties_const_de77a(node as *const NodeTMixin_c7ea)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckStringOrOddball>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_dde6::maglev_properties_const_be9dc(node as *const NodeTMixin_dde6)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckStringOrStringWrapper>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b83e::maglev_properties_const_5141c(node as *const NodeTMixin_b83e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckSymbol>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0f9c::maglev_properties_const_c92d6(node as *const NodeTMixin_0f9c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckTypedArrayBounds>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_5411::maglev_properties_const_4295c(node as *const NodeTMixin_5411)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckTypedArrayValid>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ef5c::maglev_properties_const_effc1(node as *const NodeTMixin_ef5c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckUint32IsSmi>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValue(
        this: *mut Self,
        node: *mut CheckValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_aaed::maglev_properties_const_af0f0(node as *const NodeTMixin_aaed)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckValue>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6138::maglev_properties_const_b6069(node as *const NodeTMixin_6138)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckValueEqualsInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_58d3::maglev_properties_const_4989c(node as *const NodeTMixin_58d3)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckValueEqualsString>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_cccb::maglev_properties_const_b3a7a(node as *const NodeTMixin_cccb)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedFloat64ToInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_df67::maglev_properties_const_85c61(node as *const NodeTMixin_df67)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedFloat64ToSmiSizedInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e1d0::maglev_properties_const_a8094(node as *const NodeTMixin_e1d0)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedFloat64ToUint32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_cab2::maglev_properties_const_001a2(node as *const NodeTMixin_cab2)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedHoleyFloat64ToFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d0ba::maglev_properties_const_63386(node as *const NodeTMixin_d0ba)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedHoleyFloat64ToInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_b1b3(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_59cd::maglev_properties_const_0d52b(node as *const NodeTMixin_59cd)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedHoleyFloat64ToSmiSizedInt32>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_90b7::maglev_properties_const_15c18(node as *const NodeTMixin_90b7)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedHoleyFloat64ToUint32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_9c46::maglev_properties_const_c702f(node as *const NodeTMixin_9c46)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedInt32ToUint32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_69b3::maglev_properties_const_22849(node as *const NodeTMixin_69b3)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedIntPtrToInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_2906::maglev_properties_const_b2a24(node as *const NodeTMixin_2906)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedIntPtrToUint32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a119::maglev_properties_const_519fb(node as *const NodeTMixin_a119)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedInternalizedString>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c5d8::maglev_properties_const_1ee2d(node as *const NodeTMixin_c5d8)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedNumberOrOddballToFloat64>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_4314(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c602::maglev_properties_const_d9c35(node as *const NodeTMixin_c602)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedNumberOrOddballToHoleyFloat64>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_37e1(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_edd3::maglev_properties_const_b6ad5(node as *const NodeTMixin_edd3)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedNumberOrOddballToUint8Clamped>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_07f6::maglev_properties_const_e58d4(node as *const NodeTMixin_07f6)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedNumberToFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_bd79::maglev_properties_const_505be(node as *const NodeTMixin_bd79)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedNumberToInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ba4d::maglev_properties_const_69999(node as *const NodeTMixin_ba4d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedObjectToIndex>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_58ef::maglev_properties_const_67338(node as *const NodeTMixin_58ef)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedSmiDecrement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6fdc::maglev_properties_const_62419(node as *const NodeTMixin_6fdc)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedSmiIncrement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_25df::maglev_properties_const_112b1(node as *const NodeTMixin_25df)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedSmiSizedInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_39cd::maglev_properties_const_959d5(node as *const NodeTMixin_39cd)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedSmiTagFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d79e::maglev_properties_const_621a0(node as *const NodeTMixin_d79e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedSmiTagHoleyFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_17e1::maglev_properties_const_8dea3(node as *const NodeTMixin_17e1)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedSmiTagInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_173b::maglev_properties_const_0d750(node as *const NodeTMixin_173b)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedSmiTagIntPtr>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_bd19::maglev_properties_const_4c0d9(node as *const NodeTMixin_bd19)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedSmiTagUint32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_2249::maglev_properties_const_fadb5(node as *const NodeTMixin_2249)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedSmiUntag>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_3879::maglev_properties_const_f520b(node as *const NodeTMixin_3879)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<CheckedUint32ToInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<UnconditionalControlNode, CheckpointedJump>::maglev_properties_const_d3b1f(
                node as *const NodeTMixin<UnconditionalControlNode, CheckpointedJump>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::MarkInputUses_CheckpointedJump_ptr(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Construct(
        this: *mut Self,
        node: *mut Construct,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_07ee::maglev_properties_const_da08a(node as *const NodeTMixin_07ee)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<Construct>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6dbd::maglev_properties_const_0d944(node as *const NodeTMixin_6dbd)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ConstructForwardVarargs>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_06e9::maglev_properties_const_a848d(node as *const NodeTMixin_06e9)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ConstructWithSpread>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4d66::maglev_properties_const_3019d(node as *const NodeTMixin_4d66)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ConvertReceiver>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c46c::maglev_properties_const_61302(node as *const NodeTMixin_c46c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CreateArrayLiteral>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f089::maglev_properties_const_bc285(node as *const NodeTMixin_f089)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<CreateClosure>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f26e::maglev_properties_const_f5de6(node as *const NodeTMixin_f26e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<CreateFastArrayElements>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f39e::maglev_properties_const_b62f4(node as *const NodeTMixin_f39e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CreateFunctionContext>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_19d5::maglev_properties_const_db72a(node as *const NodeTMixin_19d5)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CreateObjectLiteral>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_eaba::maglev_properties_const_36c1f(node as *const NodeTMixin_eaba)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CreateRegExpLiteral>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7f04::maglev_properties_const_35beb(node as *const NodeTMixin_7f04)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CreateShallowArrayLiteral>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f6fd::maglev_properties_const_e534d(node as *const NodeTMixin_f6fd)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<CreateShallowObjectLiteral>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Dead(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_NodeTMixin_Node_Dead_Dead::maglev_properties_const_99b40(
                node as *const NodeTMixin_NodeTMixin_Node_Dead_Dead,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Dead>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeadValue(
        this: *mut Self,
        node: *mut DeadValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c0a0::maglev_properties_const_20ac8(node as *const NodeTMixin_c0a0)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<DeadValue>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DebugBreak(
        this: *mut Self,
        node: *mut DebugBreak,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ecd1::maglev_properties_const_89c17(node as *const NodeTMixin_ecd1)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<DebugBreak>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_9f93::maglev_properties_const_5ad09(node as *const NodeTMixin_9f93)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<DefineKeyedOwnGeneric>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4f82::maglev_properties_const_2c24c(node as *const NodeTMixin_4f82)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<DefineNamedOwnGeneric>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6846::maglev_properties_const_a8d0c(node as *const NodeTMixin_6846)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<DeleteProperty>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Deopt(this: *mut Self, node: *mut Deopt, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<TerminalControlNode, Deopt>::maglev_properties_const_9d174(
                node as *const NodeTMixin<TerminalControlNode, Deopt>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Deopt>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d0e5::maglev_properties_const_d0117(node as *const NodeTMixin_d0e5)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<EnsureWritableFastElements>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4571::maglev_properties_const_7e7e7(node as *const NodeTMixin_4571)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<ExtendPropertiesBackingStore>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_bb05::maglev_properties_const_5ac04(node as *const NodeTMixin_bb05)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<FastCreateClosure>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Abs(
        this: *mut Self,
        node: *mut Float64Abs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_237b::maglev_properties_const_12216(node as *const NodeTMixin_237b)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Abs>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Add(
        this: *mut Self,
        node: *mut Float64Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_160b::maglev_properties_const_b42c3(node as *const NodeTMixin_160b)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Add>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Constant(
        this: *mut Self,
        node: *mut Float64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0a1a::maglev_properties_const_fcaef(node as *const NodeTMixin_0a1a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Constant>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_061c::maglev_properties_const_1663f(node as *const NodeTMixin_061c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64CountLeadingZeros>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Divide(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_961d::maglev_properties_const_07520(node as *const NodeTMixin_961d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Divide>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7bff::maglev_properties_const_925bb(node as *const NodeTMixin_7bff)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Exponentiate>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a243::maglev_properties_const_75723(node as *const NodeTMixin_a243)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Ieee754Binary>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_119d::maglev_properties_const_b29a1(node as *const NodeTMixin_119d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Ieee754Unary>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Max(
        this: *mut Self,
        node: *mut Float64Max,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_10cc::maglev_properties_const_7f552(node as *const NodeTMixin_10cc)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Max>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Min(
        this: *mut Self,
        node: *mut Float64Min,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_12c8::maglev_properties_const_bf804(node as *const NodeTMixin_12c8)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Min>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus(
        this: *mut Self,
        node: *mut Float64Modulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_8a54::maglev_properties_const_902bb(node as *const NodeTMixin_8a54)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Modulus>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_59f6::maglev_properties_const_310c8(node as *const NodeTMixin_59f6)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Multiply>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Negate(
        this: *mut Self,
        node: *mut Float64Negate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b704::maglev_properties_const_2ef51(node as *const NodeTMixin_b704)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Negate>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Round(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_9b72::maglev_properties_const_8af22(node as *const NodeTMixin_9b72)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Round>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f545::maglev_properties_const_f6902(node as *const NodeTMixin_f545)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64RoundToFloat32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_11b7::maglev_properties_const_fa0eb(node as *const NodeTMixin_11b7)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Float64SpeculateSafeAdd>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt(
        this: *mut Self,
        node: *mut Float64Sqrt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7928::maglev_properties_const_074e2(node as *const NodeTMixin_7928)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Sqrt>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b22f::maglev_properties_const_67eb8(node as *const NodeTMixin_b22f)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64Subtract>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6d52::maglev_properties_const_e5689(node as *const NodeTMixin_6d52)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64ToSilencedFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_3c6b::maglev_properties_const_0bc54(node as *const NodeTMixin_3c6b)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<Float64ToString>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e1a1::maglev_properties_const_35cc7(node as *const NodeTMixin_e1a1)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64ToTagged>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d5ac::maglev_properties_const_9fa3b(node as *const NodeTMixin_d5ac)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Float64ToUint8Clamped>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInNext(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c362::maglev_properties_const_df864(node as *const NodeTMixin_c362)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ForInNext>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6565::maglev_properties_const_762ce(node as *const NodeTMixin_6565)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ForInPrepare>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7854::maglev_properties_const_6a9a2(node as *const NodeTMixin_7854)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<FulfillPromise>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ac09::maglev_properties_const_8b7f4(node as *const NodeTMixin_ac09)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<FunctionEntryStackCheck>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_cdef::maglev_properties_const_56084(node as *const NodeTMixin_cdef)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<GeneratorRestoreRegister>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore(
        this: *mut Self,
        node: *mut GeneratorStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ecba::maglev_properties_const_5cbdb(node as *const NodeTMixin_ecba)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<GeneratorStore>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_53d5::maglev_properties_const_3c236(node as *const NodeTMixin_53d5)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericAdd>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_25ad::maglev_properties_const_5c372(node as *const NodeTMixin_25ad)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericBitwiseAnd>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_56aa::maglev_properties_const_3759b(node as *const NodeTMixin_56aa)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericBitwiseNot>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c2b3::maglev_properties_const_4db7b(node as *const NodeTMixin_c2b3)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericBitwiseOr>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_5a47::maglev_properties_const_e25de(node as *const NodeTMixin_5a47)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericBitwiseXor>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1228::maglev_properties_const_96b4a(node as *const NodeTMixin_1228)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericDecrement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_55e0::maglev_properties_const_e2388(node as *const NodeTMixin_55e0)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericDivide>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4c26::maglev_properties_const_cac82(node as *const NodeTMixin_4c26)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericEqual>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d787::maglev_properties_const_16c89(node as *const NodeTMixin_d787)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericExponentiate>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f03a::maglev_properties_const_21fcf(node as *const NodeTMixin_f03a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericGreaterThan>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c34b::maglev_properties_const_3eb66(node as *const NodeTMixin_c34b)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericGreaterThanOrEqual>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7fad::maglev_properties_const_1d907(node as *const NodeTMixin_7fad)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericIncrement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_085d::maglev_properties_const_ac3c9(node as *const NodeTMixin_085d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericLessThan>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b5ee::maglev_properties_const_cd6a3(node as *const NodeTMixin_b5ee)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericLessThanOrEqual>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6499::maglev_properties_const_113d4(node as *const NodeTMixin_6499)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericModulus>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_96c2::maglev_properties_const_e4ed0(node as *const NodeTMixin_96c2)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericMultiply>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ef3e::maglev_properties_const_c0e97(node as *const NodeTMixin_ef3e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericNegate>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ad1d::maglev_properties_const_51a85(node as *const NodeTMixin_ad1d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericShiftLeft>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e12a::maglev_properties_const_cf60a(node as *const NodeTMixin_e12a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericShiftRight>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1b26::maglev_properties_const_b3823(node as *const NodeTMixin_1b26)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericShiftRightLogical>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4dd9::maglev_properties_const_7e8e0(node as *const NodeTMixin_4dd9)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericStrictEqual>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1238::maglev_properties_const_ed574(node as *const NodeTMixin_1238)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GenericSubtract>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_dd2c(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_cc43::maglev_properties_const_79607(node as *const NodeTMixin_cc43)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<GetContinuationPreservedEmbedderData>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetIterator(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_3ef6::maglev_properties_const_27c94(node as *const NodeTMixin_3ef6)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GetIterator>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0e4f::maglev_properties_const_7758d(node as *const NodeTMixin_0e4f)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GetKeyedGeneric>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_44a4::maglev_properties_const_90457(node as *const NodeTMixin_44a4)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<GetSecondReturnedValue>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0d80::maglev_properties_const_c9407(node as *const NodeTMixin_0d80)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<GetTemplateObject>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_5388::maglev_properties_const_96a9f(node as *const NodeTMixin_5388)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<HandleNoHeapWritesInterrupt>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4c47::maglev_properties_const_9500c(node as *const NodeTMixin_4c47)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<HasInPrototypeChain>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1310::maglev_properties_const_6652a(node as *const NodeTMixin_1310)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<HoleyFloat64Constant>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_8695::maglev_properties_const_30bc6(node as *const NodeTMixin_8695)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<HoleyFloat64ToTagged>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Identity(
        this: *mut Self,
        node: *mut Identity,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_56f3::maglev_properties_const_451bf(node as *const NodeTMixin_56f3)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Identity>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_5507::maglev_properties_const_6d7c3(node as *const NodeTMixin_5507)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<InlinedAllocation>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*maglev_NodeTMixin_1455_f1455::maglev_properties_const_fc4ab(
                node as *const maglev_NodeTMixin_1455_f1455,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Int32AbsWithOverflow>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Add(
        this: *mut Self,
        node: *mut Int32Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_104c::maglev_properties_const_10693(node as *const NodeTMixin_104c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32Add>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a1a4::maglev_properties_const_9c7ac(node as *const NodeTMixin_a1a4)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Int32AddWithOverflow>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e448::maglev_properties_const_3ffff(node as *const NodeTMixin_e448)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32BitwiseAnd>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_612d::maglev_properties_const_36994(node as *const NodeTMixin_612d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32BitwiseNot>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_3944::maglev_properties_const_b8292(node as *const NodeTMixin_3944)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32BitwiseOr>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7d95::maglev_properties_const_53272(node as *const NodeTMixin_7d95)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32BitwiseXor>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Constant(
        this: *mut Self,
        node: *mut Int32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0c6c::maglev_properties_const_43246(node as *const NodeTMixin_0c6c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32Constant>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_85fa::maglev_properties_const_134c7(node as *const NodeTMixin_85fa)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32CountLeadingZeros>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement(
        this: *mut Self,
        node: *mut Int32Decrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_5482::maglev_properties_const_2ed87(node as *const NodeTMixin_5482)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32Decrement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_adb8::maglev_properties_const_fe926(node as *const NodeTMixin_adb8)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Int32DecrementWithOverflow>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Divide(
        this: *mut Self,
        node: *mut Int32Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_41e7::maglev_properties_const_35151(node as *const NodeTMixin_41e7)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32Divide>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_dfc0::maglev_properties_const_5f615(node as *const NodeTMixin_dfc0)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Int32DivideWithOverflow>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Increment(
        this: *mut Self,
        node: *mut Int32Increment,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d9dc::maglev_properties_const_7d6f4(node as *const NodeTMixin_d9dc)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32Increment>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_35dc::maglev_properties_const_71621(node as *const NodeTMixin_35dc)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Int32IncrementWithOverflow>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7e10::maglev_properties_const_c61f1(node as *const NodeTMixin_7e10)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Int32ModulusWithOverflow>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply(
        this: *mut Self,
        node: *mut Int32Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_65be::maglev_properties_const_78c64(node as *const NodeTMixin_65be)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32Multiply>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_500b::maglev_properties_const_06001(node as *const NodeTMixin_500b)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32MultiplyOverflownBits>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_02f9::maglev_properties_const_44850(node as *const NodeTMixin_02f9)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Int32MultiplyWithOverflow>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e66e::maglev_properties_const_a2128(node as *const NodeTMixin_e66e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Int32NegateWithOverflow>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_9c14::maglev_properties_const_7bff5(node as *const NodeTMixin_9c14)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32ShiftLeft>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_9119::maglev_properties_const_259dc(node as *const NodeTMixin_9119)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32ShiftRight>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d29e::maglev_properties_const_45fe0(node as *const NodeTMixin_d29e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32ShiftRightLogical>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract(
        this: *mut Self,
        node: *mut Int32Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a23f::maglev_properties_const_d2d2c(node as *const NodeTMixin_a23f)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32Subtract>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_5c6a::maglev_properties_const_892d7(node as *const NodeTMixin_5c6a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<Int32SubtractWithOverflow>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b115::maglev_properties_const_87ceb(node as *const NodeTMixin_b115)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32ToNumber>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_74c1::maglev_properties_const_00569(node as *const NodeTMixin_74c1)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<Int32ToString>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_2a5a::maglev_properties_const_cd3ca(node as *const NodeTMixin_2a5a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Int32ToUint8Clamped>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant(
        this: *mut Self,
        node: *mut IntPtrConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_2698::maglev_properties_const_92c0f(node as *const NodeTMixin_2698)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<IntPtrConstant>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_97d4::maglev_properties_const_d946e(node as *const NodeTMixin_97d4)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<IntPtrToNumber>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Jump(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<UnconditionalControlNode, Jump>::maglev_properties_const_23d41(
                node as *const NodeTMixin<UnconditionalControlNode, Jump>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::MarkInputUses(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<UnconditionalControlNode, JumpLoop>::maglev_properties_const_04508(
                node as *const NodeTMixin<UnconditionalControlNode, JumpLoop>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::MarkInputUses_JumpLoop_ptr(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c26d::maglev_properties_const_5c134(node as *const NodeTMixin_c26d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadContextSlot>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_aa42::maglev_properties_const_d00ac(node as *const NodeTMixin_aa42)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadContextSlotNoCells>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0335::maglev_properties_const_444a6(node as *const NodeTMixin_0335)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadDataViewByteLength>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_cb68::maglev_properties_const_79768(node as *const NodeTMixin_cb68)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadDataViewDataPointer>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_8d49::maglev_properties_const_33e06(node as *const NodeTMixin_8d49)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<LoadDictionaryField>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_321c(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a34f::maglev_properties_const_09f3d(node as *const NodeTMixin_a34f)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadDoubleConstantTypedArrayElement>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_5d44::maglev_properties_const_eb825(node as *const NodeTMixin_5d44)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadDoubleDataViewElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c9b9::maglev_properties_const_4d926(node as *const NodeTMixin_c9b9)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadDoubleTypedArrayElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_61c7::maglev_properties_const_d7e0c(node as *const NodeTMixin_61c7)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadEnumCacheLength>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a094::maglev_properties_const_2698d(node as *const NodeTMixin_a094)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadFixedArrayElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_3438::maglev_properties_const_3d348(node as *const NodeTMixin_3438)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadFixedDoubleArrayElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_3479::maglev_properties_const_43582(node as *const NodeTMixin_3479)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7fc9::maglev_properties_const_3370d(node as *const NodeTMixin_7fc9)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<LoadGlobal>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_61be::maglev_properties_const_3afa7(node as *const NodeTMixin_61be)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadHoleyFixedDoubleArrayElement>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32(
        this: *mut Self,
        node: *mut LoadInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e044::maglev_properties_const_26ad6(node as *const NodeTMixin_e044)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_9723::maglev_properties_const_21aed(node as *const NodeTMixin_9723)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadInt32DataViewElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e47e::maglev_properties_const_bc4f2(node as *const NodeTMixin_e47e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<LoadNamedFromSuperGeneric>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_dcb0::maglev_properties_const_83ac5(node as *const NodeTMixin_dcb0)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<LoadNamedGeneric>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_6291(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_88d9::maglev_properties_const_da214(node as *const NodeTMixin_88d9)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadSignedIntConstantTypedArrayElement>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0bb3::maglev_properties_const_e4ce7(node as *const NodeTMixin_0bb3)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadSignedIntTypedArrayElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_664d::maglev_properties_const_4aa63(node as *const NodeTMixin_664d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadTaggedField>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_68a5::maglev_properties_const_5238c(node as *const NodeTMixin_68a5)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadTaggedFieldByFieldIndex>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1262::maglev_properties_const_d29c3(node as *const NodeTMixin_1262)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadTypedArrayLength>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ea1a::maglev_properties_const_61110(node as *const NodeTMixin_ea1a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadUint32DataViewElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_57a2(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_552b::maglev_properties_const_540ca(node as *const NodeTMixin_552b)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadUnsignedIntConstantTypedArrayElement>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_9492::maglev_properties_const_f9703(node as *const NodeTMixin_9492)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<LoadUnsignedIntTypedArrayElement>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_2f81::maglev_properties_const_c75c2(node as *const NodeTMixin_2f81)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<MajorGCForCompilerTesting>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_625c::maglev_properties_const_61390(node as *const NodeTMixin_625c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<MapPrototypeGet>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_dbcd::maglev_properties_const_384de(node as *const NodeTMixin_dbcd)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<MapPrototypeGetInt32Key>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b4fb::maglev_properties_const_2727d(node as *const NodeTMixin_b4fb)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<MaybeGrowFastElements>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6630::maglev_properties_const_63b11(node as *const NodeTMixin_6630)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<MigrateMapIfNeeded>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NewConsString(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_aa26::maglev_properties_const_bf790(node as *const NodeTMixin_aa26)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<NewConsString>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NumberToString(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7b6b::maglev_properties_const_b54ef(node as *const NodeTMixin_7b6b)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<NumberToString>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_16ed::maglev_properties_const_68a61(node as *const NodeTMixin_16ed)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ObjectIsArray>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<ValueNode, Phi>::maglev_properties_const_23d41(node as *const NodeTMixin<ValueNode, Phi>))
                .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument(
        this: *mut Self,
        node: *mut ProcessWasmArgument,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1b6a::maglev_properties_const_61316(node as *const NodeTMixin_1b6a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<ProcessWasmArgument>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e72f::maglev_properties_const_f6f4b(node as *const NodeTMixin_e72f)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_8ca55::<ReduceInterruptBudgetForLoop>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e5ba::maglev_properties_const_6f6c2(node as *const NodeTMixin_e5ba)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ReduceInterruptBudgetForReturn>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RegisterInput(
        this: *mut Self,
        node: *mut RegisterInput,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f8ff::maglev_properties_const_fbf7f(node as *const NodeTMixin_f8ff)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<RegisterInput>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Retain(this: *mut Self, node: *mut Retain, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_NodeTMixin_Node_Retain_Retain::maglev_properties_const_d937b(
                node as *const NodeTMixin_NodeTMixin_Node_Retain_Retain,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Retain>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<ValueNode, ReturnedValue>::maglev_properties_const_91b2a(
                node as *const NodeTMixin<ValueNode, ReturnedValue>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<ReturnedValue>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_1f4e(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_985a::maglev_properties_const_9cfce(node as *const NodeTMixin_985a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<SetContinuationPreservedEmbedderData>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1287::maglev_properties_const_6c236(node as *const NodeTMixin_1287)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<SetKeyedGeneric>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7a33::maglev_properties_const_ecef8(node as *const NodeTMixin_7a33)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<SetNamedGeneric>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage(
        this: *mut Self,
        node: *mut SetPendingMessage,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_8f71::maglev_properties_const_d896a(node as *const NodeTMixin_8f71)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<SetPendingMessage>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d53d::maglev_properties_const_9d202(node as *const NodeTMixin_d53d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<SetPrototypeHas>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiToString(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0867::maglev_properties_const_64e73(node as *const NodeTMixin_0867)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<SmiToString>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_be7c::maglev_properties_const_76111(node as *const NodeTMixin_be7c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<StoreContextSlotWithWriteBarrier>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_c181(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e247::maglev_properties_const_c14d1(node as *const NodeTMixin_e247)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreDoubleConstantTypedArrayElement>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d404::maglev_properties_const_5428b(node as *const NodeTMixin_d404)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreDoubleDataViewElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_722d::maglev_properties_const_95cd4(node as *const NodeTMixin_722d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreDoubleTypedArrayElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_16eb(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1f95::maglev_properties_const_8e4de(node as *const NodeTMixin_1f95)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreFixedArrayElementNoWriteBarrier>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_e232(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ae66::maglev_properties_const_7e8a8(node as *const NodeTMixin_ae66)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreFixedArrayElementWithWriteBarrier>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6453::maglev_properties_const_2cf52(node as *const NodeTMixin_6453)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreFixedDoubleArrayElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6941::maglev_properties_const_bd13c(node as *const NodeTMixin_6941)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreFixedDoubleArrayHole>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_47a0(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_3dbb::maglev_properties_const_2a873(node as *const NodeTMixin_3dbb)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreFixedHoleyDoubleArrayElement>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_17d8::maglev_properties_const_00766(node as *const NodeTMixin_17d8)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_77df::maglev_properties_const_624d5(node as *const NodeTMixin_77df)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreFloat64ContextCell>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f79e::maglev_properties_const_cf542(node as *const NodeTMixin_f79e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<StoreGlobal>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1792::maglev_properties_const_acf63(node as *const NodeTMixin_1792)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<StoreInArrayLiteralGeneric>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_54b6::maglev_properties_const_8edb1(node as *const NodeTMixin_54b6)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_af54::maglev_properties_const_9ec7f(node as *const NodeTMixin_af54)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreInt32ContextCell>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_3498::maglev_properties_const_dc9f1(node as *const NodeTMixin_3498)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreInt32DataViewElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_e05b(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e707::maglev_properties_const_5fb3d(node as *const NodeTMixin_e707)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreIntConstantTypedArrayElement>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_cce4::maglev_properties_const_8f3fe(node as *const NodeTMixin_cce4)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreIntTypedArrayElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreMap(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_435f::maglev_properties_const_8f749(node as *const NodeTMixin_435f)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreMap>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_efa0::maglev_properties_const_4b2fa(node as *const NodeTMixin_efa0)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreSmiContextCell>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1e55::maglev_properties_const_ae463(node as *const NodeTMixin_1e55)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreTaggedFieldNoWriteBarrier>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_698c::maglev_properties_const_766cf(node as *const NodeTMixin_698c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreTaggedFieldWithWriteBarrier>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_a835(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_cc8a::maglev_properties_const_d5cc2(node as *const NodeTMixin_cc8a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StoreTrustedPointerFieldWithWriteBarrier>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringAt(
        this: *mut Self,
        node: *mut StringAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_2883::maglev_properties_const_7e5ea(node as *const NodeTMixin_2883)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StringAt>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringConcat(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_994c::maglev_properties_const_1177b(node as *const NodeTMixin_994c)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<StringConcat>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringEqual(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4934::maglev_properties_const_0948c(node as *const NodeTMixin_4934)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<StringEqual>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6510::maglev_properties_const_d6ced(node as *const NodeTMixin_6510)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StringIndexOf>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLength(
        this: *mut Self,
        node: *mut StringLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_6402::maglev_properties_const_de8cf(node as *const NodeTMixin_6402)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StringLength>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_343a::maglev_properties_const_edc7f(node as *const NodeTMixin_343a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<StringLocaleCompareIntl>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSlice(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0dd0::maglev_properties_const_51a86(node as *const NodeTMixin_0dd0)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StringSlice>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_442a::maglev_properties_const_c3f0a(node as *const NodeTMixin_442a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<StringSubstring>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_048f::maglev_properties_const_c2ffb(node as *const NodeTMixin_048f)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<TaggedCountLeadingZeros>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_2c30::maglev_properties_const_5b29b(node as *const NodeTMixin_2c30)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_8ca55::<TestInstanceOf>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin::<TerminalControlNode, Throw>::maglev_properties_const_9576d(
                node as *const NodeTMixin<TerminalControlNode, Throw>,
            ))
            .is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<Throw>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b9a0::maglev_properties_const_8073f(node as *const NodeTMixin_b9a0)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ThrowIfNotCallable>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1751::maglev_properties_const_e2157(node as *const NodeTMixin_1751)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ThrowIfNotSuperConstructor>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e540::maglev_properties_const_0ac4b(node as *const NodeTMixin_e540)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ThrowReferenceErrorIfTdzHole>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_825b(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1d5d::maglev_properties_const_74215(node as *const NodeTMixin_1d5d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ThrowSuperAlreadyCalledIfNotTdzHole>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_26e3::maglev_properties_const_b465b(node as *const NodeTMixin_26e3)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ThrowSuperNotCalledIfTdzHole>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_7215::maglev_properties_const_8a933(node as *const NodeTMixin_7215)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ToName>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_8367::maglev_properties_const_cdc90(node as *const NodeTMixin_8367)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ToNumberOrNumeric>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToObject(
        this: *mut Self,
        node: *mut ToObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_e486::maglev_properties_const_19aaf(node as *const NodeTMixin_e486)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ToObject>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToString(
        this: *mut Self,
        node: *mut ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_b6fb::maglev_properties_const_d4445(node as *const NodeTMixin_b6fb)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_9aa29::<ToString>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_49ba::maglev_properties_const_45cc7(node as *const NodeTMixin_49ba)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<TransitionAndStoreArrayElement>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_02b5::maglev_properties_const_3c769(node as *const NodeTMixin_02b5)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<TransitionElementsKind>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(NodeBase::regalloc_info(node as *const NodeBase), {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ec9d::maglev_properties_const_cd859(node as *const NodeTMixin_ec9d)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<TransitionElementsKindOrCheckMap>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_59f3(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f11a::maglev_properties_const_3922b(node as *const NodeTMixin_f11a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<TruncateCheckedNumberAsSafeIntToInt32>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_b78f(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_fc16::maglev_properties_const_4dd9f(node as *const NodeTMixin_fc16)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<TruncateCheckedNumberOrOddballToInt32>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_8254::maglev_properties_const_b9d00(node as *const NodeTMixin_8254)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<TruncateFloat64AsSafeIntToInt32>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0c85::maglev_properties_const_4a240(node as *const NodeTMixin_0c85)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<TruncateFloat64ToInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_7529(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_8153::maglev_properties_const_01365(node as *const NodeTMixin_8153)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<TruncateHoleyFloat64AsSafeIntToInt32>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_379a::maglev_properties_const_2fdb3(node as *const NodeTMixin_379a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<TruncateHoleyFloat64ToInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1fc1::maglev_properties_const_6e881(node as *const NodeTMixin_1fc1)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<TruncateUint32ToInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_a208(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f255::maglev_properties_const_513ea(node as *const NodeTMixin_f255)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_cd201::<TruncateUnsafeNumberAsSafeIntToInt32>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_13d5(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0df8::maglev_properties_const_e03ae(node as *const NodeTMixin_0df8)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<TruncateUnsafeNumberOrOddballToInt32>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant(
        this: *mut Self,
        node: *mut TrustedConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4b6e::maglev_properties_const_340c4(node as *const NodeTMixin_4b6e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<TrustedConstant>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant(
        this: *mut Self,
        node: *mut Uint32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_37b8::maglev_properties_const_a2b86(node as *const NodeTMixin_37b8)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Uint32Constant>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ccae::maglev_properties_const_63516(node as *const NodeTMixin_ccae)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Uint32ToNumber>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_d627::maglev_properties_const_0dbf9(node as *const NodeTMixin_d627)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<Uint32ToUint8Clamped>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_ecd6::maglev_properties_const_725cc(node as *const NodeTMixin_ecd6)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeFloat64ToHoleyFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_2313::maglev_properties_const_0d87d(node as *const NodeTMixin_2313)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeFloat64ToInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_1bcb::maglev_properties_const_6e643(node as *const NodeTMixin_1bcb)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeHoleyFloat64ToFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c949::maglev_properties_const_8fc09(node as *const NodeTMixin_c949)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeHoleyFloat64ToInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_550a::maglev_properties_const_ad95b(node as *const NodeTMixin_550a)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeInt32ToUint32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c896::maglev_properties_const_78e99(node as *const NodeTMixin_c896)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeNumberOrOddballToFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_817a(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_043e::maglev_properties_const_4c549(node as *const NodeTMixin_043e)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeNumberOrOddballToHoleyFloat64>(
            this, node, state,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_4dd4::maglev_properties_const_f6836(node as *const NodeTMixin_4dd4)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeNumberToFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_22f7::maglev_properties_const_f165b(node as *const NodeTMixin_22f7)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeSmiTagFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f5fe::maglev_properties_const_1ea93(node as *const NodeTMixin_f5fe)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeSmiTagHoleyFloat64>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_f6a1::maglev_properties_const_8ab15(node as *const NodeTMixin_f6a1)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeSmiTagInt32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_a446::maglev_properties_const_c70ee(node as *const NodeTMixin_a446)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeSmiTagIntPtr>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_9077::maglev_properties_const_f9623(node as *const NodeTMixin_9077)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeSmiTagUint32>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_0057::maglev_properties_const_70d5d(node as *const NodeTMixin_0057)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UnsafeSmiUntag>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_5750::maglev_properties_const_7b921(node as *const NodeTMixin_5750)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<UpdateJSArrayLength>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_VirtualObject(
        this: *mut Self,
        node: *mut VirtualObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_2d64::maglev_properties_const_23d41(node as *const NodeTMixin_2d64)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = VirtualObject::id(node);
            }
            (*loop_used_nodes).last_call = VirtualObject::id(node);
        }
        Self::MarkInputUses_VirtualObject(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        RegallocNodeInfo::set_id(ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo, {
            let v_1 = (*this).next_node_id_;
            (*this).next_node_id_ = v_1.wrapping_add(1);
            v_1
        });
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if !loop_used_nodes.is_null()
            && (*NodeTMixin_c783::maglev_properties_const_b2bcb(node as *const NodeTMixin_c783)).is_call()
            && BasicBlock::has_state((*loop_used_nodes).header)
        {
            if (*loop_used_nodes).first_call == kInvalidNodeId {
                (*loop_used_nodes).first_call = NodeBase::id(node as *const NodeBase);
            }
            (*loop_used_nodes).last_call = NodeBase::id(node as *const NodeBase);
        }
        Self::maglev_MarkInputUses_T_ProcessingState_ref_230_c5b27::<WeakMapPrototypeGet>(this, node, state);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn MarkInputUses_VirtualObject(
        this: *mut Self,
        mut node: *mut VirtualObject,
        state: *const ProcessingState,
    ) {
        let mut loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        // Mark input uses in the same order as inputs are assigned in the register
        // allocator (see StraightForwardRegisterAllocator::AssignInputs).
        NodeBase::maglev_ForAllInputsInRegallocAssignmentOrder_Lambda_Lambda_ref_12115_b629a(
            node as *mut NodeBase,
            &mut LiveRangeAndNextUseProcessor_MarkInputUses_Lambda::<VirtualObject> {
                this_: this,
                node: &raw mut node,
                loop_used_nodes: &raw mut loop_used_nodes,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessor_MarkInputUses_Lambda<NodeT> {
    pub this_: *mut LiveRangeAndNextUseProcessor,
    pub node: *mut *mut NodeT,
    pub loop_used_nodes: *mut *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
}

impl<NodeT: Copy> LiveRangeAndNextUseProcessor_MarkInputUses_Lambda<NodeT> {
    #[inline]
    pub unsafe fn maglev_call_InputAllocationPolicy_Input_const_a2faf(
        this: *const Self,
        p1: NodeBase_InputAllocationPolicy,
        input: Input,
    ) {
        LiveRangeAndNextUseProcessor::MarkUse(
            (*this).this_,
            input.node(),
            NodeBase::id(*(*this).node as *const NodeBase),
            input.location(),
            *(*this).loop_used_nodes,
        );
    }
}

impl LiveRangeAndNextUseProcessor_MarkInputUses_Lambda<VirtualObject> {
    #[inline]
    pub unsafe fn maglev_call_InputAllocationPolicy_Input_const_ab450(
        this: *const Self,
        p1: NodeBase_InputAllocationPolicy,
        input: Input,
    ) {
        LiveRangeAndNextUseProcessor::MarkUse(
            (*this).this_,
            input.node(),
            VirtualObject::id(*(*this).node),
            input.location(),
            *(*this).loop_used_nodes,
        );
    }
}

impl LiveRangeAndNextUseProcessor {
    // Specialize the two unconditional jumps to extend their Phis' inputs' live
    // ranges.

    #[inline]
    pub unsafe fn MarkInputUses_JumpLoop_ptr(this: *mut Self, node: *mut JumpLoop, state: *const ProcessingState) {
        let predecessor_id = BasicBlock::predecessor_id(ProcessingState::block(state));
        let target = UnconditionalControlNode::target(&raw const (*node).base.base.base.base);
        let use_ = NodeBase::id(&raw const (*node).base.base.base.base.base.base);
        rt::local!(loop_used_nodes, LiveRangeAndNextUseProcessor_LoopUsedNodes);
        LiveRangeAndNextUseProcessor_LoopUsedNodes::ctor(
            loop_used_nodes,
            vector_LoopUsedNodes::back(&raw mut (*this).loop_used_nodes_),
        );
        let _loop_used_nodes = rt::guard(loop_used_nodes);
        vector_LoopUsedNodes::__Cr_pop_back_2f2fb(&raw mut (*this).loop_used_nodes_);
        let outer_loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        if BasicBlock::has_phi(target) {
            let range_1 = BasicBlock::phis(target);
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                let input = NodeBase::input(&raw mut (*phi).base.base, predecessor_id);
                Self::MarkUse(this, input.node(), use_, input.location(), outer_loop_used_nodes);
                ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut begin_1);
            }
        }
        if !map_ValueNode_ptr_NodeUse::empty(&raw const (*loop_used_nodes).used_nodes) {
            // Try to avoid unnecessary reloads or spills across the back-edge based
            // on use positions and calls inside the loop.
            let loop_info = &raw mut (*raw_hash_set_1ad9_iterator::op_arrow(
                &raw_hash_set_1ad9::emplace_u32_Zone_ptr_0(
                    &raw mut (*(*this).regalloc_block_info_).loop_info_.base.base,
                    &mut BasicBlock::id((*loop_used_nodes).header),
                    &mut MaglevCompilationInfo::zone((*this).compilation_info_),
                )
                .first,
            ))
            .second;
            let mut begin_2 =
                map_ValueNode_ptr_NodeUse::begin::<__tree_node_d314>(&raw mut (*loop_used_nodes).used_nodes);
            let end_2 = map_ValueNode_ptr_NodeUse::end::<__tree_node_d314>(&raw mut (*loop_used_nodes).used_nodes);
            while __Cr_op_ne_T_T_c0603::<*mut ValueNode, LiveRangeAndNextUseProcessor_NodeUse, __tree_node_d314>(
                begin_2, end_2,
            ) {
                let p = *__map_iterator::<__tree_iterator_6baa>::__Cr_op_deref_const_c8ca7(&raw const begin_2);
                // If the node is used before the first call and after the last call,
                // keep it in a register across the back-edge.
                if p.second.first_register_use != kInvalidNodeId
                    && ((*loop_used_nodes).first_call == kInvalidNodeId
                        || (p.second.first_register_use <= (*loop_used_nodes).first_call
                            && p.second.last_register_use > (*loop_used_nodes).last_call))
                {
                    ZoneList::<*mut ValueNode>::internal_Add_T_Zone_ptr_6ae47(
                        &raw mut (*loop_info).reload_hints_,
                        p.first,
                        MaglevCompilationInfo::zone((*this).compilation_info_),
                    );
                }
                // If the node is not used, or used after the first call and before the
                // last call, keep it spilled across the back-edge.
                if p.second.first_register_use == kInvalidNodeId
                    || ((*loop_used_nodes).first_call != kInvalidNodeId
                        && p.second.first_register_use > (*loop_used_nodes).first_call
                        && p.second.last_register_use <= (*loop_used_nodes).last_call)
                {
                    ZoneList::<*mut ValueNode>::internal_Add_T_Zone_ptr_6ae47(
                        &raw mut (*loop_info).spill_hints_,
                        p.first,
                        MaglevCompilationInfo::zone((*this).compilation_info_),
                    );
                }
                __map_iterator::<__tree_iterator_6baa>::op_inc(&raw mut begin_2);
            }
            // Uses of nodes in this loop may need to propagate to an outer loop, so
            // that they're lifetime is extended there too.
            // TODO(leszeks): We only need to extend the lifetime in one outermost
            // loop, allow nodes to be "moved" between lifetime extensions.
            let used_node_inputs = Zone::AllocateVector::<pair<*mut ValueNode, InputLocation>>(
                MaglevCompilationInfo::zone((*this).compilation_info_),
                map_ValueNode_ptr_NodeUse::size(&raw const (*loop_used_nodes).used_nodes),
            );
            let mut i: i32 = 0;
            let mut begin_3 =
                map_ValueNode_ptr_NodeUse::begin::<__tree_node_d314>(&raw mut (*loop_used_nodes).used_nodes);
            let end_3 = map_ValueNode_ptr_NodeUse::end::<__tree_node_d314>(&raw mut (*loop_used_nodes).used_nodes);
            while __Cr_op_ne_T_T_c0603::<*mut ValueNode, LiveRangeAndNextUseProcessor_NodeUse, __tree_node_d314>(
                begin_3, end_3,
            ) {
                let parts = __map_iterator::<__tree_iterator_6baa>::__Cr_op_deref_const_c8ca7(&raw const begin_3);
                let used_node = __Cr_get_T_598_adfe9::<*mut ValueNode, LiveRangeAndNextUseProcessor_NodeUse>(parts);
                let input_pair = used_node_inputs.op_index(i as usize);
                i = i.wrapping_add(1);
                (*input_pair).first = *used_node;
                rt::new_at(&raw mut (*input_pair).second, InputLocation::new());
                Self::MarkUse(this, *used_node, use_, &raw mut (*input_pair).second, outer_loop_used_nodes);
                __map_iterator::<__tree_iterator_6baa>::op_inc(&raw mut begin_3);
            }
            JumpLoop::set_used_nodes(node, used_node_inputs);
        }
    }

    #[inline]
    pub unsafe fn MarkInputUses(this: *mut Self, node: *mut Jump, state: *const ProcessingState) {
        Self::MarkJumpInputUses(
            this,
            NodeBase::id(&raw const (*node).base.base.base.base.base.base),
            UnconditionalControlNode::target(&raw const (*node).base.base.base.base),
            state,
        );
    }

    #[inline]
    pub unsafe fn MarkInputUses_CheckpointedJump_ptr(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) {
        Self::MarkJumpInputUses(
            this,
            NodeBase::id(&raw const (*node).base.base.base.base.base.base),
            UnconditionalControlNode::target(&raw const (*node).base.base.base.base),
            state,
        );
    }

    #[inline]
    pub unsafe fn MarkJumpInputUses(
        this: *mut Self,
        use_: u32,
        target: *mut BasicBlock,
        state: *const ProcessingState,
    ) {
        let i = BasicBlock::predecessor_id(ProcessingState::block(state));
        if !BasicBlock::has_phi(target) {
            return;
        }
        let loop_used_nodes = Self::GetCurrentLoopUsedNodes(this);
        let phis = BasicBlock::phis(target);
        let mut it = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(phis);
        while !{
            let a_1 = ThreadedListBase_Phi_EmptyBase::end(phis);
            it.op_eq(a_1)
        } {
            let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut it);
            if !ValueNode::is_used(phi as *const ValueNode) {
                // Skip unused phis -- we're processing phis out of order with the dead
                // node sweeping processor, so we will still observe unused phis here.
                // We can eagerly remove them while we're at it so that the dead node
                // sweeping processor doesn't have to revisit them.
                it = ThreadedListBase_Phi_EmptyBase::base_RemoveAt_Iterator__4ecb6(phis, it);
            } else {
                let input = NodeBase::input(&raw mut (*phi).base.base, i);
                Self::MarkUse(this, input.node(), use_, input.location(), loop_used_nodes);
                ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut it);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessor_NodeUse {
    /// First and last register use inside a loop.
    pub first_register_use: u32,
    pub last_register_use: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessor_LoopUsedNodes {
    pub used_nodes: map_ValueNode_ptr_NodeUse,
    pub first_call: u32,
    pub last_call: u32,
    pub header: *mut BasicBlock,
}

impl rt::Destroy for LiveRangeAndNextUseProcessor_LoopUsedNodes {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes) {
        LiveRangeAndNextUseProcessor_LoopUsedNodes::dtor(this)
    }
}

impl LiveRangeAndNextUseProcessor_LoopUsedNodes {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        map_ValueNode_ptr_NodeUse::ctor_T(&raw mut (*this).used_nodes, &raw mut (*p1).used_nodes);
        (*this).first_call = (*p1).first_call;
        (*this).last_call = (*p1).last_call;
        (*this).header = (*p1).header;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_ValueNode_ptr_NodeUse::__Cr_dtor_d75ed(&raw mut (*this).used_nodes); }
}

impl LiveRangeAndNextUseProcessor {
    #[inline]
    pub unsafe fn GetCurrentLoopUsedNodes(this: *mut Self) -> *mut LiveRangeAndNextUseProcessor_LoopUsedNodes {
        if vector_LoopUsedNodes::empty(&raw const (*this).loop_used_nodes_) {
            return std::ptr::null_mut::<LiveRangeAndNextUseProcessor_LoopUsedNodes>();
        }
        vector_LoopUsedNodes::back(&raw mut (*this).loop_used_nodes_)
    }

    #[inline]
    pub unsafe fn MarkUse(
        this: *mut Self,
        mut node: *mut ValueNode,
        use_id: u32,
        input: *mut InputLocation,
        loop_used_nodes: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    ) {
        RegallocValueNodeInfo::record_next_use(ValueNode::regalloc_info(node), use_id, input);
        // If we are in a loop, loop_used_nodes is non-null. In this case, check if
        // the incoming node is from outside the loop, and make sure to extend its
        // lifetime to the loop end if yes.
        if !loop_used_nodes.is_null() {
            // If the node's id is smaller than the smallest id inside the loop, then
            // it must have been created before the loop. This means that it's alive
            // on loop entry, and therefore has to be alive across the loop back edge
            // too.
            if NodeBase::id(&raw const (*node).base.base) < BasicBlock::first_id((*loop_used_nodes).header) {
                let mut parts = map_ValueNode_ptr_NodeUse::emplace_ValueNode_ptr_ref_NodeUse(
                    &raw mut (*loop_used_nodes).used_nodes,
                    &raw mut node,
                    &mut LiveRangeAndNextUseProcessor_NodeUse {
                        first_register_use: kInvalidNodeId,
                        last_register_use: kInvalidNodeId,
                    },
                );
                let it = __Cr_get_T_610_8d36b::<__map_iterator<__tree_iterator_6baa>, bool>(&raw mut parts);
                if (*ValueLocation::operand(input as *mut ValueLocation)).IsUnallocated() {
                    let operand = UnallocatedOperand::cast_InstructionOperand_ref(ValueLocation::operand(
                        input as *mut ValueLocation,
                    ));
                    if operand.HasRegisterPolicy()
                        || operand.HasFixedRegisterPolicy()
                        || operand.HasFixedFPRegisterPolicy()
                    {
                        if (*__map_iterator::<__tree_iterator_6baa>::__Cr_op_arrow_const_f7497(it))
                            .second
                            .first_register_use
                            == kInvalidNodeId
                        {
                            (*__map_iterator::<__tree_iterator_6baa>::__Cr_op_arrow_const_f7497(it))
                                .second
                                .first_register_use = use_id;
                        }
                        (*__map_iterator::<__tree_iterator_6baa>::__Cr_op_arrow_const_f7497(it))
                            .second
                            .last_register_use = use_id;
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn MarkCheckpointNodes_EagerDeoptInfo(
        this: *mut Self,
        node: *mut NodeBase,
        deopt_info: *mut EagerDeoptInfo,
        mut loop_used_nodes: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
        state: *const ProcessingState,
    ) {
        let mut use_id = NodeBase::id(node) as i32;
        if !DeoptInfo::has_input_locations(deopt_info as *const DeoptInfo) {
            let mut count: usize = 0;
            EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_261b6(
                deopt_info,
                &mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407::<EagerDeoptInfo> {
                    count: &raw mut count,
                    _of: std::marker::PhantomData,
                },
            );
            DeoptInfo::InitializeInputLocations(
                deopt_info as *mut DeoptInfo,
                MaglevCompilationInfo::zone((*this).compilation_info_),
                count,
            );
        }
        let mut input = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_55695(
            deopt_info,
            &mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411::<EagerDeoptInfo> {
                this_: this,
                use_id: &raw mut use_id,
                input: &raw mut input,
                loop_used_nodes: &raw mut loop_used_nodes,
                _of: std::marker::PhantomData,
            },
        );
        let _cmp = CmpEQImpl_f9cc(input, DeoptInfo::input_locations_end(deopt_info as *const DeoptInfo));
        rt::check!(_cmp, V8_Fatal, c"input == deopt_info->input_locations_end()");
    }

    #[inline]
    pub unsafe fn MarkCheckpointNodes_LazyDeoptInfo(
        this: *mut Self,
        node: *mut NodeBase,
        deopt_info: *mut LazyDeoptInfo,
        mut loop_used_nodes: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
        state: *const ProcessingState,
    ) {
        let mut use_id = NodeBase::id(node) as i32;
        if !DeoptInfo::has_input_locations(deopt_info as *const DeoptInfo) {
            let mut count: usize = 0;
            LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_003dc(
                deopt_info,
                &mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407::<LazyDeoptInfo> {
                    count: &raw mut count,
                    _of: std::marker::PhantomData,
                },
            );
            DeoptInfo::InitializeInputLocations(
                deopt_info as *mut DeoptInfo,
                MaglevCompilationInfo::zone((*this).compilation_info_),
                count,
            );
        }
        let mut input = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_67b18(
            deopt_info,
            &mut LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411::<LazyDeoptInfo> {
                this_: this,
                use_id: &raw mut use_id,
                input: &raw mut input,
                loop_used_nodes: &raw mut loop_used_nodes,
                _of: std::marker::PhantomData,
            },
        );
        let _cmp = CmpEQImpl_f9cc(input, DeoptInfo::input_locations_end(deopt_info as *const DeoptInfo));
        rt::check!(_cmp, V8_Fatal, c"input == deopt_info->input_locations_end()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT> {
    pub count: *mut usize,
    pub _of: std::marker::PhantomData<DeoptInfoT>,
}

impl<DeoptInfoT: Copy> LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_407<DeoptInfoT> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ValueNode) { *(*this).count = (*(*this).count).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT> {
    pub this_: *mut LiveRangeAndNextUseProcessor,
    pub use_id: *mut i32,
    pub input: *mut *mut InputLocation,
    pub loop_used_nodes: *mut *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    pub _of: std::marker::PhantomData<DeoptInfoT>,
}

impl<DeoptInfoT: Copy> LiveRangeAndNextUseProcessor_MarkCheckpointNodes_Lambda_411<DeoptInfoT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        LiveRangeAndNextUseProcessor::MarkUse(
            (*this).this_,
            node,
            *(*this).use_id as u32,
            *(*this).input,
            *(*this).loop_used_nodes,
        );
        *(*this).input = (*(*this).input).add(1);
    }
}
