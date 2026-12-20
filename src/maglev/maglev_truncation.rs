// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-truncation.cc, src/maglev/maglev-truncation.h

use crate::lib::__optional::comparison::op_eq_i32_i32_0;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::__ranges::transform_view::{
    ranges_op_eq___iterator_0_ref___iterator_0_ref_f41a5,
    ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a,
    ranges_transform_view_iota_view_i32_i32_Lambda_c584e,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_ValueNode_ptr_16;
use crate::src::common::globals::{kMaxSafeIntegerUint64, kMaxUInt32, kMinAdditiveSafeIntegerFeedback};
use crate::src::common::scoped_modification::ScopedModification_NodeBase_ptr;
use crate::src::copies::lib::__memory::allocator::allocator_ValueNode_ptr;
use crate::src::copies::lib::__optional::optional::{optional_OpProperties, optional_isize};
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9addd,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d349c,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8, endl_i8_char_traits_i8,
    op_shl_StdoutStream_PrintNodeBrief_0, op_shl_StdoutStream_const_i8_ptr_0, op_shl_StdoutStream_i32_0,
};
use crate::src::copies::lib::initializer_list::initializer_list_ValueNode_ptr;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_2057;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_f401;
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNodeBrief};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_ir::{
    Abort, AllocateElementsArray, AllocationBlock, ArgumentsElements, ArgumentsLength, AssertEscapeAnalysisElided,
    AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32, AssumeMap, AssumeType, BigIntBinaryOperation,
    BigIntCompare, BigIntNegate, BranchIfFloat64Compare, BranchIfFloat64IsHole, BranchIfFloat64IsUndefinedOrHole,
    BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32BitwiseAndNonZero,
    BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue, BranchIfJSReceiver,
    BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue, BranchIfTypedArrayBounds,
    BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt, Call, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
    CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike, CallWithSpread,
    ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckCacheIndicesNotCleared, CheckConstructResult,
    CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue,
    CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckHomomorphicMap,
    CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds,
    CheckJSReceiverOrNullOrUndefined, CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap,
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
    ConstructForwardVarargs, ConstructWithSpread, ControlNode, ConvertHoleToUndefined, ConvertReceiver,
    CreateArrayLiteral, CreateClosure, CreateFastArrayElements, CreateFunctionContext, CreateObjectLiteral,
    CreateRegExpLiteral, CreateShallowArrayLiteral, CreateShallowObjectLiteral, Dead, DeadValue, DebugBreak,
    DefineKeyedOwnGeneric, DefineNamedOwnGeneric, DeleteProperty, Deopt, DeoptFrame, DeoptInfo, EagerDeoptInfo,
    EnsureWritableFastElements, ExtendPropertiesBackingStore, FastCreateClosure, FixedInputNodeTMixin_2_eac7,
    Float64Abs, Float64Add, Float64BinaryNode_Float64Add_0, Float64BinaryNode_Float64Divide_3,
    Float64BinaryNode_Float64Multiply_2, Float64BinaryNode_Float64SpeculateSafeAdd_0,
    Float64BinaryNode_Float64Subtract_1, Float64Compare, Float64Constant, Float64CountLeadingZeros, Float64Divide,
    Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min, Float64Modulus,
    Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64SameValue, Float64SpeculateSafeAdd,
    Float64Sqrt, Float64Subtract, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToString, Float64ToTagged,
    Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck, GapMove,
    GeneratorRestoreRegister, GeneratorStore, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr,
    GenericBitwiseXor, GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan,
    GenericGreaterThanOrEqual, GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus,
    GenericMultiply, GenericNegate, GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual,
    GenericSubtract, GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue,
    GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation, Input,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Identity, Int32Increment, Int32IncrementWithOverflow,
    Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow,
    Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract,
    Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped, IntPtrConstant,
    IntPtrToBoolean, IntPtrToNumber, IsCommutativeNode, IsInt32BitwiseBinaryOperationNode, Jump, JumpLoop,
    LazyDeoptInfo, LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength, LoadDataViewDataPointer,
    LoadDictionaryField, LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement, LoadDoubleTypedArrayElement,
    LoadEnumCacheLength, LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadGlobal,
    LoadHoleyFixedDoubleArrayElement, LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric, LoadNamedGeneric,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
    LoadTaggedFieldByFieldIndex, LoadTypedArrayLength, LoadUint32DataViewElement,
    LoadUnsignedIntConstantTypedArrayElement, LoadUnsignedIntTypedArrayElement, LogicalNot, MajorGCForCompilerTesting,
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node, NodeBase,
    NodeTMixin_0057, NodeTMixin_02b5, NodeTMixin_02f9, NodeTMixin_0335, NodeTMixin_043e, NodeTMixin_048f,
    NodeTMixin_061c, NodeTMixin_06e9, NodeTMixin_07ee, NodeTMixin_07f6, NodeTMixin_085d, NodeTMixin_0867,
    NodeTMixin_0a1a, NodeTMixin_0bb3, NodeTMixin_0c6c, NodeTMixin_0d80, NodeTMixin_0dd0, NodeTMixin_0df8,
    NodeTMixin_0e4f, NodeTMixin_0faa, NodeTMixin_104c, NodeTMixin_10cc, NodeTMixin_119d, NodeTMixin_11b7,
    NodeTMixin_1228, NodeTMixin_1238, NodeTMixin_1262, NodeTMixin_1287, NodeTMixin_12c8, NodeTMixin_1310,
    NodeTMixin_160b, NodeTMixin_16ea, NodeTMixin_16ed, NodeTMixin_173b, NodeTMixin_1792, NodeTMixin_17e1,
    NodeTMixin_19d5, NodeTMixin_1a77, NodeTMixin_1ae3, NodeTMixin_1b26, NodeTMixin_1b6a, NodeTMixin_1bcb,
    NodeTMixin_1fc1, NodeTMixin_206f, NodeTMixin_2249, NodeTMixin_22f1, NodeTMixin_22f7, NodeTMixin_237b,
    NodeTMixin_23d2, NodeTMixin_25ad, NodeTMixin_25df, NodeTMixin_2698, NodeTMixin_2883, NodeTMixin_28f0,
    NodeTMixin_2906, NodeTMixin_2a5a, NodeTMixin_2c30, NodeTMixin_2d64, NodeTMixin_3438, NodeTMixin_343a,
    NodeTMixin_3479, NodeTMixin_35dc, NodeTMixin_37b8, NodeTMixin_3879, NodeTMixin_3944, NodeTMixin_39cd,
    NodeTMixin_3c6b, NodeTMixin_3ef6, NodeTMixin_41e7, NodeTMixin_442a, NodeTMixin_44a4, NodeTMixin_4571,
    NodeTMixin_4922, NodeTMixin_4934, NodeTMixin_4b6e, NodeTMixin_4c26, NodeTMixin_4c47, NodeTMixin_4d66,
    NodeTMixin_4dd4, NodeTMixin_4dd9, NodeTMixin_4f1c, NodeTMixin_4f82, NodeTMixin_500b, NodeTMixin_5270,
    NodeTMixin_53d5, NodeTMixin_5482, NodeTMixin_5507, NodeTMixin_550a, NodeTMixin_552b, NodeTMixin_55e0,
    NodeTMixin_56aa, NodeTMixin_56eb, NodeTMixin_5750, NodeTMixin_58ef, NodeTMixin_59cc, NodeTMixin_59cd,
    NodeTMixin_59f6, NodeTMixin_5a47, NodeTMixin_5aa0, NodeTMixin_5b97, NodeTMixin_5ba6, NodeTMixin_5c6a,
    NodeTMixin_5c9c, NodeTMixin_5d44, NodeTMixin_612d, NodeTMixin_613f, NodeTMixin_61be, NodeTMixin_61c1,
    NodeTMixin_61c7, NodeTMixin_625c, NodeTMixin_6402, NodeTMixin_6499, NodeTMixin_6510, NodeTMixin_6565,
    NodeTMixin_65be, NodeTMixin_6630, NodeTMixin_664d, NodeTMixin_6846, NodeTMixin_68a5, NodeTMixin_69b3,
    NodeTMixin_6a65, NodeTMixin_6aed, NodeTMixin_6d52, NodeTMixin_6dbd, NodeTMixin_6fdc, NodeTMixin_70aa,
    NodeTMixin_7215, NodeTMixin_74c1, NodeTMixin_7928, NodeTMixin_7a33, NodeTMixin_7b6b, NodeTMixin_7bff,
    NodeTMixin_7c52, NodeTMixin_7d95, NodeTMixin_7de0, NodeTMixin_7e10, NodeTMixin_7f04, NodeTMixin_7fad,
    NodeTMixin_7fc9, NodeTMixin_7fd2, NodeTMixin_8153, NodeTMixin_8185, NodeTMixin_8254, NodeTMixin_8367,
    NodeTMixin_85fa, NodeTMixin_8695, NodeTMixin_88d9, NodeTMixin_8a54, NodeTMixin_8d49, NodeTMixin_8f34,
    NodeTMixin_8f71, NodeTMixin_9077, NodeTMixin_90b7, NodeTMixin_9119, NodeTMixin_9492, NodeTMixin_961d,
    NodeTMixin_967e, NodeTMixin_96c2, NodeTMixin_9723, NodeTMixin_97d4, NodeTMixin_994c, NodeTMixin_9b72,
    NodeTMixin_9c14, NodeTMixin_9c34, NodeTMixin_9c46, NodeTMixin_9f93, NodeTMixin_NodeTMixin_ValueNode_Call_Call,
    NodeTMixin_ValueNode_Phi, NodeTMixin_a094, NodeTMixin_a119, NodeTMixin_a1a4, NodeTMixin_a23f, NodeTMixin_a243,
    NodeTMixin_a34f, NodeTMixin_a393, NodeTMixin_a446, NodeTMixin_a6f9, NodeTMixin_aa26, NodeTMixin_aa42,
    NodeTMixin_ad1d, NodeTMixin_adb8, NodeTMixin_b0ea, NodeTMixin_b115, NodeTMixin_b22f, NodeTMixin_b35d,
    NodeTMixin_b4fb, NodeTMixin_b5ee, NodeTMixin_b6fb, NodeTMixin_b704, NodeTMixin_b9d8, NodeTMixin_ba4d,
    NodeTMixin_bb05, NodeTMixin_bc03, NodeTMixin_bca3, NodeTMixin_bd19, NodeTMixin_bd79, NodeTMixin_c0a0,
    NodeTMixin_c26d, NodeTMixin_c2b3, NodeTMixin_c34b, NodeTMixin_c362, NodeTMixin_c46c, NodeTMixin_c506,
    NodeTMixin_c5d8, NodeTMixin_c602, NodeTMixin_c783, NodeTMixin_c896, NodeTMixin_c9b9, NodeTMixin_ca88,
    NodeTMixin_cab2, NodeTMixin_cb68, NodeTMixin_cc43, NodeTMixin_ccae, NodeTMixin_cccb, NodeTMixin_cdef,
    NodeTMixin_cfc7, NodeTMixin_d0ba, NodeTMixin_d0e5, NodeTMixin_d1a7, NodeTMixin_d29e, NodeTMixin_d53d,
    NodeTMixin_d5ac, NodeTMixin_d627, NodeTMixin_d787, NodeTMixin_d79e, NodeTMixin_d7a6, NodeTMixin_d9dc,
    NodeTMixin_dbcd, NodeTMixin_dcb0, NodeTMixin_df67, NodeTMixin_dfc0, NodeTMixin_e044, NodeTMixin_e095,
    NodeTMixin_e12a, NodeTMixin_e1a1, NodeTMixin_e1d0, NodeTMixin_e448, NodeTMixin_e47e, NodeTMixin_e486,
    NodeTMixin_e66e, NodeTMixin_e78c, NodeTMixin_ea1a, NodeTMixin_eaba, NodeTMixin_ecd6, NodeTMixin_ed0a,
    NodeTMixin_edd3, NodeTMixin_ef3e, NodeTMixin_f03a, NodeTMixin_f089, NodeTMixin_f11a, NodeTMixin_f255,
    NodeTMixin_f26e, NodeTMixin_f39e, NodeTMixin_f3fd, NodeTMixin_f545, NodeTMixin_f5fe, NodeTMixin_f6a1,
    NodeTMixin_f6fd, NodeTMixin_f79e, NodeTMixin_f7ce, NodeTMixin_f8ff, NodeTMixin_fa1b, NodeTMixin_fa88,
    NodeTMixin_fc16, NumberToString, ObjectIsArray, Opcode, OpcodeToString, Phi, ProcessWasmArgument,
    ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn, RegisterInput, RestLength, Retain, Return,
    ReturnedValue, RootConstant, SetContinuationPreservedEmbedderData, SetKeyedGeneric, SetNamedGeneric,
    SetPendingMessage, SetPrototypeHas, SmiConstant, SmiToString, StoreContextSlotWithWriteBarrier,
    StoreDoubleConstantTypedArrayElement, StoreDoubleDataViewElement, StoreDoubleTypedArrayElement,
    StoreFixedArrayElementNoWriteBarrier, StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement,
    StoreFixedDoubleArrayHole, StoreFixedHoleyDoubleArrayElement, StoreFloat64, StoreFloat64ContextCell, StoreGlobal,
    StoreInArrayLiteralGeneric, StoreInt32, StoreInt32ContextCell, StoreInt32DataViewElement,
    StoreIntConstantTypedArrayElement, StoreIntTypedArrayElement, StoreMap, StoreSmiContextCell,
    StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier, StoreTrustedPointerFieldWithWriteBarrier,
    StringAt, StringConcat, StringEqual, StringIndexOf, StringLength, StringLocaleCompareIntl, StringSlice,
    StringSubstring, Switch, TaggedCountLeadingZeros, TaggedEqual, TaggedIndexConstant, TaggedNotEqual, TestInstanceOf,
    TestTypeOf, TestUndetectable, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName,
    ToNumberOrNumeric, ToObject, ToString, TransitionAndStoreArrayElement, TransitionElementsKind,
    TransitionElementsKindOrCheckMap, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, ValueNode, VirtualObject, WeakMapPrototypeGet, maglev_NodeTMixin_1455_f1455, opcode,
    value_representation,
};
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducer_TruncationProcessor};
use crate::src::numbers::conversions::DoubleToInt32;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone_containers::ZoneAbslFlatHashMap_ValueNode_ptr_isize_Hash_Eq;

impl TruncationProcessor {
    pub unsafe fn UnwrapInputs(this: *mut Self, node: *mut NodeBase) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(node) {
            'next: {
                let input: *mut ValueNode = NodeBase::input(node, i).node();
                if input.is_null() {
                    break 'next;
                }
                let unwrapped = ValueNode::UnwrapIdentities(input);
                if unwrapped != input {
                    if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                        {
                            rt::large_temp!(t_1, StdoutStream);
                            StdoutStream::ctor(t_1.p());
                            ostream::__Cr_op_shl_fn_54236(op_shl_StdoutStream_PrintNodeBrief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(op_shl_StdoutStream_PrintNodeBrief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_87c52(op_shl_StdoutStream_PrintNodeBrief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(t_1.live(), c"[maglev-truncation] ".as_ptr() as *const [i8; 21]), c"unwrapping input ".as_ptr() as *const [i8; 18]), i), c" of ".as_ptr() as *const [i8; 5]), &PrintNodeBrief::new(node)), c" from ".as_ptr() as *const [i8; 7]), &PrintNodeBrief::new(&raw const (*input).base.base)), c" to ".as_ptr() as *const [i8; 5]), &PrintNodeBrief::new(&raw const (*unwrapped).base.base)) as *mut ostream, Some(endl_i8_char_traits_i8))
                        };
                    }
                    NodeBase::change_input(node, i, unwrapped);
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducer_TruncationProcessor::set_current_block(&raw mut (*this).reducer_, block);
        (*this).current_node_index_ = 0;
        block_process_result::kContinue
    }

    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducer_TruncationProcessor::FlushNodesToBlock(&raw mut (*this).reducer_);
        block_process_result::kContinue
    }

    pub unsafe fn PreProcessNode_Node_ptr(this: *mut Self, node: *mut Node, state: *const ProcessingState) {
        if MaglevReducer_TruncationProcessor::has_graph_labeller(&raw const (*this).reducer_) {
            MaglevReducer_TruncationProcessor::SetCurrentProvenance(
                &raw mut (*this).reducer_,
                *MaglevGraphLabeller::GetNodeProvenance(
                    MaglevReducer_TruncationProcessor::graph_labeller(&raw const (*this).reducer_),
                    node as *const NodeBase,
                ),
            );
        }
        MaglevReducer_TruncationProcessor::SetNewNodePosition(
            &raw mut (*this).reducer_,
            BasicBlockPosition::At(ProcessingState::node_index(state)),
        );
        Self::UnwrapInputs(this, node as *mut NodeBase);
    }

    pub unsafe fn PostProcessNode_Node_ptr(this: *mut Self, p1: *mut Node) {}

    pub unsafe fn PreProcessNode(this: *mut Self, node: *mut Phi, state: *const ProcessingState) {
        Self::UnwrapInputs(this, &raw mut (*node).base.base);
    }

    pub unsafe fn PostProcessNode(this: *mut Self, p1: *mut Phi) {}

    pub unsafe fn PreProcessNode_ControlNode_ptr(
        this: *mut Self,
        node: *mut ControlNode,
        state: *const ProcessingState,
    ) {
        Self::UnwrapInputs(this, node as *mut NodeBase);
        MaglevReducer_TruncationProcessor::SetNewNodePosition(&raw mut (*this).reducer_, BasicBlockPosition::End());
    }

    pub unsafe fn PostProcessNode_ControlNode_ptr(this: *mut Self, p1: *mut ControlNode) {}

    pub unsafe fn NonInt32InputCount(this: *mut Self, node: *mut ValueNode) -> i32 {
        let mut non_int32_input_count: i32 = 0;
        let mut range_1 = NodeBase::inputs(&raw mut (*node).base.base);
        let mut begin_1 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::begin(&raw mut range_1);
        let end_1 = ranges_transform_view_iota_view_i32_i32_Lambda_c584e::end(&raw mut range_1);
        while !ranges_op_eq___iterator_0_ref___iterator_0_ref_f41a5(begin_1, end_1) {
            'next: {
                let input: Input = begin_1.op_deref();
                let input_node: *mut ValueNode = input.node();
                if !ValueNode::is_int32(input_node) {
                    if NodeBase::Is_Float64Constant(&raw const (*input_node).base.base)
                        && ValueNode::GetStaticRange(input_node).IsSafeInt()
                    {
                        // We can truncate Float64 constants if they're in the safe integer
                        // range.
                        break 'next;
                    }
                    if NodeBase::Is_ChangeInt32ToFloat64(&raw const (*input_node).base.base) {
                        // We can always truncate this safe conversion.
                        break 'next;
                    }
                    non_int32_input_count = non_int32_input_count.wrapping_add(1);
                }
            }
            ranges_transform_view_iota_view_i32_i32_Lambda___iterator_0_7606a::op_inc(&raw mut begin_1);
        }
        non_int32_input_count
    }

    pub unsafe fn ConvertInputsToFloat64(this: *mut Self, node: *mut ValueNode) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(&raw const (*node).base.base) {
            let input = NodeBase::input_node(&raw mut (*node).base.base, i);
            if ValueNode::is_int32(input) {
                let converted_input: *mut ValueNode =
                    &raw mut (*MaglevReducer_TruncationProcessor::AddNewNodeNoInputConversion_ChangeInt32ToFloat64(
                        &raw mut (*this).reducer_,
                        initializer_list_ValueNode_ptr {
                            __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ))
                    .base
                    .base
                    .base
                    .base;
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(op_shl_StdoutStream_PrintNodeBrief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(op_shl_StdoutStream_PrintNodeBrief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(t_1.live(), c"[maglev-truncation] ".as_ptr() as *const [i8; 21]), c"converting input ".as_ptr() as *const [i8; 18]), i), c" of ".as_ptr() as *const [i8; 5]), &PrintNodeBrief::new(&raw const (*node).base.base)), c" to ".as_ptr() as *const [i8; 5]), &PrintNodeBrief::new(&raw const (*converted_input).base.base)) as *mut ostream, Some(endl_i8_char_traits_i8))
                    };
                }
                NodeBase::change_input(&raw mut (*node).base.base, i, converted_input);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn GetTruncatedInt32Input(this: *mut Self, node: *mut ValueNode, index: i32) -> *mut ValueNode {
        let mut input = NodeBase::input_node(&raw mut (*node).base.base, index);
        let f64_cst = NodeBase::TryCast_Float64Constant(&raw mut (*input).base.base);
        if !f64_cst.is_null() {
            input = Self::GetTruncatedInt32Constant(this, Float64::get_scalar(&Float64Constant::value(f64_cst)));
        } else if NodeBase::Is_ChangeInt32ToFloat64(&raw const (*input).base.base) {
            input = NodeBase::input(&raw mut (*input).base.base, 0).node();
        }
        input
    }

    pub unsafe fn GetSpeculatedTruncatedInt32Input(
        this: *mut Self,
        node: *mut ValueNode,
        index: i32,
    ) -> *mut ValueNode {
        let mut input = NodeBase::input_node(&raw mut (*node).base.base, index);
        let f64_cst = NodeBase::TryCast_Float64Constant(&raw mut (*input).base.base);
        if !f64_cst.is_null() {
            input = Self::GetTruncatedInt32Constant(this, Float64::get_scalar(&Float64Constant::value(f64_cst)));
        } else if NodeBase::Is_ChangeInt32ToFloat64(&raw const (*input).base.base) {
            input = NodeBase::input(&raw mut (*input).base.base, 0).node();
        } else if NodeBase::Is_UnsafeNumberToFloat64(&raw const (*input).base.base) {
            input = &raw mut (*MaglevReducer_TruncationProcessor::AddNewNodeNoInputConversion_7e40(
                &raw mut (*this).reducer_,
                initializer_list_ValueNode_ptr {
                    __begin_: &[NodeBase::input_node(&raw mut (*input).base.base, 0)] as *const [*mut ValueNode; 1]
                        as *const *mut ValueNode,
                    __size_: 1,
                },
            ))
            .base
            .base
            .base
            .base;
        } else if NodeBase::Is_CheckedNumberToFloat64(&raw const (*input).base.base) {
            input = &raw mut (*MaglevReducer_TruncationProcessor::AddNewNodeNoInputConversion_df2c(
                &raw mut (*this).reducer_,
                initializer_list_ValueNode_ptr {
                    __begin_: &[NodeBase::input_node(&raw mut (*input).base.base, 0)] as *const [*mut ValueNode; 1]
                        as *const *mut ValueNode,
                    __size_: 1,
                },
            ))
            .base
            .base
            .base
            .base;
        } else if ValueNode::is_float64(input) {
            input = &raw mut (*MaglevReducer_TruncationProcessor::AddNewNodeNoInputConversion_TruncateFloat64AsSafeIntToInt32(&raw mut (*this).reducer_, initializer_list_ValueNode_ptr { __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode, __size_: 1 })).base.base.base.base;
        }
        input
    }

    pub unsafe fn EnsureTruncatedInt32Inputs(this: *mut Self, node: *mut ValueNode) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(&raw const (*node).base.base) {
            let input = NodeBase::input_node(&raw mut (*node).base.base, i);
            let truncated = Self::GetTruncatedInt32Input(this, node, i);
            if input != truncated {
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(op_shl_StdoutStream_PrintNodeBrief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(op_shl_StdoutStream_PrintNodeBrief_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(op_shl_StdoutStream_i32_0(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(__Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(t_1.live(), c"[maglev-truncation] ".as_ptr() as *const [i8; 21]), c"truncating input ".as_ptr() as *const [i8; 18]), i), c" of ".as_ptr() as *const [i8; 5]), &PrintNodeBrief::new(&raw const (*node).base.base)), c" to ".as_ptr() as *const [i8; 5]), &PrintNodeBrief::new(&raw const (*truncated).base.base)) as *mut ostream, Some(endl_i8_char_traits_i8))
                    };
                }
                NodeBase::change_input(&raw mut (*node).base.base, i, truncated);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ProcessTruncatedConversion(this: *mut Self, node: *mut ValueNode) -> ProcessResult {
        if Self::NonInt32InputCount(this, node) == 0 {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_StdoutStream_PrintNodeBrief_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_9addd(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                    t_1.live(),
                                    c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                ),
                                c"eliding truncated conversion ".as_ptr() as *const [i8; 30],
                            ),
                            &PrintNodeBrief::new(&raw const (*node).base.base),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWithIdentityTo(&raw mut (*node).base.base, Self::GetTruncatedInt32Input(this, node, 0));
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    pub unsafe fn GetTruncatedInt32Constant(this: *mut Self, constant: f64) -> *mut ValueNode {
        if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_i32_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_b1801(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                t_1.live(),
                                c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                            ),
                            c"created int32 constant ".as_ptr() as *const [i8; 24],
                        ),
                        DoubleToInt32(constant),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        MaglevReducer_TruncationProcessor::GetInt32Constant(&raw mut (*this).reducer_, DoubleToInt32(constant))
            as *mut ValueNode
    }

    pub unsafe fn is_tracing_enabled(this: *mut Self) -> bool {
        MaglevReducer_TruncationProcessor::is_tracing_enabled(&raw const (*this).reducer_)
    }
}

// Truncating an operation to Int32 replaces a rounded Number result by an
// exact wrapping one, so it is only value equivalent while every intermediate
// it is computed from stays exactly representable as a double. One past
// Number.MAX_SAFE_INTEGER: 2^53 is still exactly representable.
pub const kMaxExactlyRepresentableValue: isize = kMaxSafeIntegerUint64 as isize + 1;

pub const kMaxSaturatedValue: isize = kMaxExactlyRepresentableValue + 1;

#[inline]
pub unsafe fn RefinedInputRange(mut node: *mut ValueNode) -> Range {
    node = ValueNode::UnwrapIdentities(node);
    let mut refined = Range::All();
    match NodeBase::opcode(&raw const (*node).base.base) {
        opcode::kInt32BitwiseAnd => {
            for i in 0..2i32 {
                let mut mask = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base, i);
                if mask.__Cr_to_bool_const_7d003() && *optional_i32::__Cr_op_deref_ddeea(&raw mut mask) >= 0 {
                    refined = Range::new_isize(0, *optional_i32::__Cr_op_deref_ddeea(&raw mut mask) as isize);
                    break;
                }
            }
        }
        opcode::kInt32ShiftRight => {
            let mut shift = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base, 1);
            if shift.__Cr_to_bool_const_7d003() {
                let s: i32 = *optional_i32::__Cr_op_deref_ddeea(&raw mut shift) & 0x1f;
                refined = Range::new_isize(
                    ((-2147483647i32).wrapping_sub(1) as isize).wrapping_shr(s as u32),
                    2147483647isize.wrapping_shr(s as u32),
                );
            }
        }
        opcode::kInt32ShiftRightLogical => {
            let mut shift = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base, 1);
            if shift.__Cr_to_bool_const_7d003() {
                let s: i32 = *optional_i32::__Cr_op_deref_ddeea(&raw mut shift) & 0x1f;
                refined = Range::new_isize(0, 4294967295isize.wrapping_shr(s as u32));
            }
        }
        _ => {}
    }
    Range::Intersect(refined, ValueNode::GetStaticRange(node))
}

#[inline]
pub unsafe fn GetMaxExactValueOfRange(range: Range) -> isize {
    if range.is_empty() {
        return kMaxSaturatedValue;
    }
    let mut min = Range::min(&raw const range);
    let mut max = Range::max(&raw const range);
    if !min.base.base.base.base.base.has_value() || !max.base.base.base.base.base.has_value() {
        return kMaxSaturatedValue;
    }
    if *optional_isize::__Cr_op_deref_fbba5(&raw mut min) < -kMaxExactlyRepresentableValue
        || *optional_isize::__Cr_op_deref_fbba5(&raw mut max) > kMaxExactlyRepresentableValue
    {
        return kMaxSaturatedValue;
    }
    (*optional_isize::__Cr_op_deref_fbba5(&raw mut min))
        .wrapping_neg()
        .max(*optional_isize::__Cr_op_deref_fbba5(&raw mut max))
}

#[inline]
pub unsafe fn IsAdditiveOperation(opcode: Opcode) -> bool {
    match opcode {
        opcode::kFloat64Add
        | opcode::kFloat64Subtract
        | opcode::kFloat64SpeculateSafeAdd
        | opcode::kInt32Add
        | opcode::kInt32Subtract
        | opcode::kInt32AddWithOverflow
        | opcode::kInt32SubtractWithOverflow => true,
        _ => false,
    }
}

// This pass propagates updates for the `CanTruncateToInt32` flag.
// At the end of the pass, if a node has `CanTruncateToInt32` then all its uses
// can handle the node's output being truncated to an int32. IMPORTANT: This is
// a necessary, but not sufficient, condition. The actual truncation will only
// occur if all of the node's inputs can be truncated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor {
    // Memoised GetMaxExactValue of every node it has been asked about.
    pub max_exact_value_: ZoneAbslFlatHashMap_ValueNode_ptr_isize_Hash_Eq,
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_ValueNode_ptr_isize_Hash_Eq::dtor(&raw mut (*this).max_exact_value_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph) {
        ZoneAbslFlatHashMap_ValueNode_ptr_isize_Hash_Eq::ctor(&raw mut (*this).max_exact_value_, Graph::zone(graph), 0);
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(this: *mut Self, node: *mut AllocateElementsArray) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_dc025(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_AllocateElementsArray_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_b9d8::opcode(node as *const NodeTMixin_b9d8)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_AllocateElementsArray(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock(this: *mut Self, node: *mut AllocationBlock) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5c9c::opcode(node as *const NodeTMixin_5c9c)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(this: *mut Self, node: *mut ArgumentsElements) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_fa88::opcode(node as *const NodeTMixin_fa88)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength(this: *mut Self, node: *mut ArgumentsLength) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_bca3::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(this: *mut Self, node: *mut BigIntBinaryOperation) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_047b2(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_BigIntBinaryOperation_Lambda_128 { this_: this },
        );
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_9bbdd(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_BigIntBinaryOperation_Lambda_133 { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_b0ea::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(this: *mut Self, node: *mut BigIntCompare) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_59cc::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(this: *mut Self, node: *mut BigIntNegate) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d1a7::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1a77::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_BuiltinStringFromCharCode(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_f52d(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_967e::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_0a38(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Call(this: *mut Self, node: *mut Call) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_fd219(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_Call_Lambda_128 { this_: this },
        );
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_bf74c(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_Call_Lambda_133 { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_NodeTMixin_ValueNode_Call_Call::opcode(
            node as *const NodeTMixin_NodeTMixin_ValueNode_Call_Call,
        )) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(this: *mut Self, node: *mut CallBuiltin) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_3a893(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_CallBuiltin_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_16ea::opcode(node as *const NodeTMixin_16ea)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs(this: *mut Self, node: *mut CallForwardVarargs) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_02b32(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_CallForwardVarargs_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_a6f9::opcode(node as *const NodeTMixin_a6f9)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction(this: *mut Self, node: *mut CallKnownApiFunction) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_e6ec3(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CallKnownApiFunction_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_a393::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin(this: *mut Self, node: *mut CallKnownBuiltin) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_14617(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_CallKnownBuiltin_Lambda_128 { this_: this },
        );
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_9578f(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_CallKnownBuiltin_Lambda_133 { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7c52::opcode(node as *const NodeTMixin_7c52)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction(this: *mut Self, node: *mut CallKnownJSFunction) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_b0527(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_CallKnownJSFunction_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_8185::opcode(node as *const NodeTMixin_8185)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallRuntime(this: *mut Self, node: *mut CallRuntime) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_0464f(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_CallRuntime_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_bc03::opcode(node as *const NodeTMixin_bc03)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallSelf(this: *mut Self, node: *mut CallSelf) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_64878(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_CallSelf_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_fa1b::opcode(node as *const NodeTMixin_fa1b)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(this: *mut Self, node: *mut CallWithArrayLike) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_3551d(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CallWithArrayLike_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1ae3::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread(this: *mut Self, node: *mut CallWithSpread) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_f787f(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CallWithSpread_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_70aa::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4922::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_ChangeFloat64ToHoleyFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7de0::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_ChangeInt32ToHoleyFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(this: *mut Self, node: *mut ChangeIntPtrToFloat64) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0faa::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_ChangeIntPtrToFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64(this: *mut Self, node: *mut ChangeUint32ToFloat64) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_e095::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_ChangeUint32ToFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7fd2::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_ChangeUint32ToHoleyFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult(this: *mut Self, node: *mut CheckConstructResult) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c506::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_8ad18(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckDerivedConstructResult_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_cfc7::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(this: *mut Self, node: *mut CheckedFloat64ToInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_8b732(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedFloat64ToInt32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_cccb::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedFloat64ToInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_57d22(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedFloat64ToSmiSizedInt32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_df67::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedFloat64ToSmiSizedInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32(this: *mut Self, node: *mut CheckedFloat64ToUint32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_bd9c4(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedFloat64ToUint32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_e1d0::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedFloat64ToUint32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_b2603(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedHoleyFloat64ToFloat64_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_cab2::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedHoleyFloat64ToFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_99931(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedHoleyFloat64ToInt32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d0ba::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedHoleyFloat64ToInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_233a(this: *mut Self, node: *mut CheckedHoleyFloat64ToSmiSizedInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_9bb8b(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_233a_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_59cd::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_dd5b(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_8c6d4(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedHoleyFloat64ToUint32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_90b7::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedHoleyFloat64ToUint32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32(this: *mut Self, node: *mut CheckedInt32ToUint32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_3c7d6(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedInt32ToUint32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_9c46::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedInt32ToUint32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(this: *mut Self, node: *mut CheckedIntPtrToInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_ede02(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedIntPtrToInt32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_69b3::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedIntPtrToInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32(this: *mut Self, node: *mut CheckedIntPtrToUint32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_fc0b2(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedIntPtrToUint32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_2906::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedIntPtrToUint32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_b76e1(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedInternalizedString_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_a119::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_e44a6(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_CheckedNumberOrOddballToFloat64_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c5d8::opcode(node as *const NodeTMixin_c5d8)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_90cd(this: *mut Self, node: *mut CheckedNumberOrOddballToHoleyFloat64) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_ca2a0(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_90cd_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c602::opcode(node as *const NodeTMixin_c602)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_aa81(this: *mut Self, node: *mut CheckedNumberOrOddballToUint8Clamped) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_56337(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_aa81_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_edd3::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(this: *mut Self, node: *mut CheckedNumberToFloat64) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_bbcba(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedNumberToFloat64_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_07f6::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(this: *mut Self, node: *mut CheckedNumberToInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_86739(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedNumberToInt32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_bd79::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(this: *mut Self, node: *mut CheckedObjectToIndex) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_7e4ac(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedObjectToIndex_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_ba4d::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement(this: *mut Self, node: *mut CheckedSmiDecrement) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_7f30c(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedSmiDecrement_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_58ef::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement(this: *mut Self, node: *mut CheckedSmiIncrement) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_a22af(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedSmiIncrement_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6fdc::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32(this: *mut Self, node: *mut CheckedSmiSizedInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_bda98(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedSmiSizedInt32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_25df::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedSmiSizedInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(this: *mut Self, node: *mut CheckedSmiTagFloat64) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_5dcca(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedSmiTagFloat64_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_39cd::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedSmiTagFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_82c36(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedSmiTagHoleyFloat64_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d79e::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedSmiTagHoleyFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(this: *mut Self, node: *mut CheckedSmiTagInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_68b04(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedSmiTagInt32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_17e1::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedSmiTagInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(this: *mut Self, node: *mut CheckedSmiTagIntPtr) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_e4b79(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedSmiTagIntPtr_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_173b::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedSmiTagIntPtr(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(this: *mut Self, node: *mut CheckedSmiTagUint32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_42fe5(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedSmiTagUint32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_bd19::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedSmiTagUint32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag(this: *mut Self, node: *mut CheckedSmiUntag) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_d47c1(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedSmiUntag_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_2249::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(this: *mut Self, node: *mut CheckedUint32ToInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_e3735(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckedUint32ToInt32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_3879::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CheckedUint32ToInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConsStringMap(this: *mut Self, node: *mut ConsStringMap) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d7a6::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Construct(this: *mut Self, node: *mut Construct) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_5c8e4(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Construct_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_07ee::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_381c1(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_ConstructForwardVarargs_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6dbd::opcode(node as *const NodeTMixin_6dbd)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread(this: *mut Self, node: *mut ConstructWithSpread) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_b9c78(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ConstructWithSpread_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_06e9::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined(this: *mut Self, node: *mut ConvertHoleToUndefined) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4f1c::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(this: *mut Self, node: *mut ConvertReceiver) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4d66::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral(this: *mut Self, node: *mut CreateArrayLiteral) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_adc71(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CreateArrayLiteral_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c46c::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(this: *mut Self, node: *mut CreateClosure) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f089::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f26e::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_CreateFastArrayElements(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(this: *mut Self, node: *mut CreateFunctionContext) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_17f27(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CreateFunctionContext_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f39e::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral(this: *mut Self, node: *mut CreateObjectLiteral) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_8e2f2(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CreateObjectLiteral_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_19d5::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral(this: *mut Self, node: *mut CreateRegExpLiteral) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_3868c(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CreateRegExpLiteral_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_eaba::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_ec802(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CreateShallowArrayLiteral_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7f04::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_5803a(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CreateShallowObjectLiteral_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f6fd::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeadValue(this: *mut Self, node: *mut DeadValue) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c0a0::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(this: *mut Self, node: *mut DefineKeyedOwnGeneric) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_52920(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_DefineKeyedOwnGeneric_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_9f93::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(this: *mut Self, node: *mut DefineNamedOwnGeneric) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_3ba38(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_DefineNamedOwnGeneric_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4f82::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(this: *mut Self, node: *mut DeleteProperty) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_f0d64(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_DeleteProperty_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6846::opcode(node as *const NodeTMixin_6846)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d0e5::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_0256f(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ExtendPropertiesBackingStore_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4571::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(this: *mut Self, node: *mut FastCreateClosure) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_4c267(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_FastCreateClosure_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_bb05::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Abs(this: *mut Self, node: *mut Float64Abs) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_237b::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Abs(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Add(this: *mut Self, node: *mut Float64Add) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_160b::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            if Self::GetMaxExactValue(this, &raw mut (*node).base.base.base.base.base) > kMaxExactlyRepresentableValue {
                ValueNode::set_can_truncate_to_int32(&raw mut (*node).base.base.base.base.base, false);
                Self::UnsetCanTruncateToInt32Inputs_Float64Add(this, node);
                return process_result::kContinue;
            }
            // Otherwise don't unset truncation...
            return process_result::kContinue;
        }
        Self::UnsetCanTruncateToInt32Inputs_Float64Add(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Compare(this: *mut Self, node: *mut Float64Compare) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_28f0::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Compare(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Constant(this: *mut Self, node: *mut Float64Constant) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0a1a::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_061c::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64CountLeadingZeros(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Divide(this: *mut Self, node: *mut Float64Divide) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_961d::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Divide(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(this: *mut Self, node: *mut Float64Exponentiate) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7bff::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Exponentiate(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(this: *mut Self, node: *mut Float64Ieee754Binary) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_a243::opcode(node as *const NodeTMixin_a243)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Ieee754Binary(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(this: *mut Self, node: *mut Float64Ieee754Unary) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_119d::opcode(node as *const NodeTMixin_119d)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Ieee754Unary(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Max(this: *mut Self, node: *mut Float64Max) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_10cc::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Max(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Min(this: *mut Self, node: *mut Float64Min) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_12c8::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Min(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus(this: *mut Self, node: *mut Float64Modulus) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_8a54::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Modulus(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply(this: *mut Self, node: *mut Float64Multiply) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_59f6::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Multiply(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Negate(this: *mut Self, node: *mut Float64Negate) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_b704::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Negate(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Round(this: *mut Self, node: *mut Float64Round) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_9b72::opcode(node as *const NodeTMixin_9b72)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Round(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32(this: *mut Self, node: *mut Float64RoundToFloat32) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f545::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64RoundToFloat32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue(this: *mut Self, node: *mut Float64SameValue) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5aa0::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64SameValue(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_fa459(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Float64SpeculateSafeAdd_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_11b7::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            if Self::GetMaxExactValue(this, &raw mut (*node).base.base.base.base.base) > kMaxExactlyRepresentableValue {
                ValueNode::set_can_truncate_to_int32(&raw mut (*node).base.base.base.base.base, false);
                Self::UnsetCanTruncateToInt32Inputs_Float64SpeculateSafeAdd(this, node);
                return process_result::kContinue;
            }
            // Otherwise don't unset truncation...
            return process_result::kContinue;
        }
        Self::UnsetCanTruncateToInt32Inputs_Float64SpeculateSafeAdd(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt(this: *mut Self, node: *mut Float64Sqrt) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7928::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64Sqrt(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract(this: *mut Self, node: *mut Float64Subtract) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_b22f::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            if Self::GetMaxExactValue(this, &raw mut (*node).base.base.base.base.base) > kMaxExactlyRepresentableValue {
                ValueNode::set_can_truncate_to_int32(&raw mut (*node).base.base.base.base.base, false);
                Self::UnsetCanTruncateToInt32Inputs_Float64Subtract(this, node);
                return process_result::kContinue;
            }
            // Otherwise don't unset truncation...
            return process_result::kContinue;
        }
        Self::UnsetCanTruncateToInt32Inputs_Float64Subtract(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean(this: *mut Self, node: *mut Float64ToBoolean) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_ed0a::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64ToBoolean(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6d52::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64ToSilencedFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(this: *mut Self, node: *mut Float64ToString) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_ef3c9(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Float64ToString_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_3c6b::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64ToString(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(this: *mut Self, node: *mut Float64ToTagged) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_e1a1::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64ToTagged(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped(this: *mut Self, node: *mut Float64ToUint8Clamped) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d5ac::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Float64ToUint8Clamped(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInNext(this: *mut Self, node: *mut ForInNext) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_be265(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ForInNext_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c362::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(this: *mut Self, node: *mut ForInPrepare) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6565::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_cdef::opcode(node as *const NodeTMixin_cdef)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(this: *mut Self, node: *mut GenericAdd) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_ad02c(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericAdd_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_53d5::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(this: *mut Self, node: *mut GenericBitwiseAnd) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_37445(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericBitwiseAnd_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_25ad::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(this: *mut Self, node: *mut GenericBitwiseNot) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_417e8(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericBitwiseNot_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_56aa::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(this: *mut Self, node: *mut GenericBitwiseOr) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_6bf76(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericBitwiseOr_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c2b3::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(this: *mut Self, node: *mut GenericBitwiseXor) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_50644(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericBitwiseXor_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5a47::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(this: *mut Self, node: *mut GenericDecrement) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_81476(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericDecrement_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1228::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(this: *mut Self, node: *mut GenericDivide) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_b7fe4(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericDivide_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_55e0::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(this: *mut Self, node: *mut GenericEqual) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_5d497(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericEqual_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4c26::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(this: *mut Self, node: *mut GenericExponentiate) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_f0770(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericExponentiate_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d787::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(this: *mut Self, node: *mut GenericGreaterThan) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_2a54d(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericGreaterThan_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f03a::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_ef6a0(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericGreaterThanOrEqual_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c34b::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(this: *mut Self, node: *mut GenericIncrement) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_4c5fa(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericIncrement_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7fad::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(this: *mut Self, node: *mut GenericLessThan) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_8f67e(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericLessThan_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_085d::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(this: *mut Self, node: *mut GenericLessThanOrEqual) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_4a2af(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericLessThanOrEqual_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_b5ee::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(this: *mut Self, node: *mut GenericModulus) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_51cd1(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericModulus_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6499::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(this: *mut Self, node: *mut GenericMultiply) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_15eec(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericMultiply_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_96c2::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(this: *mut Self, node: *mut GenericNegate) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_2d46d(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericNegate_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_ef3e::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(this: *mut Self, node: *mut GenericShiftLeft) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_d85de(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericShiftLeft_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_ad1d::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(this: *mut Self, node: *mut GenericShiftRight) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_43bbd(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericShiftRight_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_e12a::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_98ad7(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericShiftRightLogical_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1b26::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(this: *mut Self, node: *mut GenericStrictEqual) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_80aa7(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericStrictEqual_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4dd9::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(this: *mut Self, node: *mut GenericSubtract) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_c4872(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GenericSubtract_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1238::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_c0ab(this: *mut Self, node: *mut GetContinuationPreservedEmbedderData) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_cc43::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetIterator(this: *mut Self, node: *mut GetIterator) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_c831e(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_GetIterator_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_3ef6::opcode(node as *const NodeTMixin_3ef6)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(this: *mut Self, node: *mut GetKeyedGeneric) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_be956(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GetKeyedGeneric_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0e4f::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue(this: *mut Self, node: *mut GetSecondReturnedValue) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_44a4::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(this: *mut Self, node: *mut GetTemplateObject) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_0964a(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_GetTemplateObject_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0d80::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(this: *mut Self, node: *mut HasInPrototypeChain) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_81da5(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_HasInPrototypeChain_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4c47::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HeapConstant(this: *mut Self, node: *mut HeapConstant) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_ca88::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant(this: *mut Self, node: *mut HoleyFloat64Constant) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1310::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_e78c::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_HoleyFloat64IsUndefinedOrHole(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(this: *mut Self, node: *mut HoleyFloat64ToTagged) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_8695::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_HoleyFloat64ToTagged(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InitialValue(this: *mut Self, node: *mut InitialValue) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5ba6::opcode(node as *const NodeTMixin_5ba6)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation(this: *mut Self, node: *mut InlinedAllocation) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5507::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow(this: *mut Self, node: *mut Int32AbsWithOverflow) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_f3cef(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Int32AbsWithOverflow_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(maglev_NodeTMixin_1455_f1455::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32AbsWithOverflow(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Add(this: *mut Self, node: *mut Int32Add) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_104c::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            if Self::GetMaxExactValue(this, &raw mut (*node).base.base.base.base.base) > kMaxExactlyRepresentableValue {
                ValueNode::set_can_truncate_to_int32(&raw mut (*node).base.base.base.base.base, false);
                Self::UnsetCanTruncateToInt32Inputs_Int32Add(this, node);
                return process_result::kContinue;
            }
            // Otherwise don't unset truncation...
            return process_result::kContinue;
        }
        Self::UnsetCanTruncateToInt32Inputs_Int32Add(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow(this: *mut Self, node: *mut Int32AddWithOverflow) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_bfb00(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Int32AddWithOverflow_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_a1a4::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            if Self::GetMaxExactValue(this, &raw mut (*node).base.base.base.base.base) > kMaxExactlyRepresentableValue {
                ValueNode::set_can_truncate_to_int32(&raw mut (*node).base.base.base.base.base, false);
                Self::UnsetCanTruncateToInt32Inputs_Int32AddWithOverflow(this, node);
                return process_result::kContinue;
            }
            // Otherwise don't unset truncation...
            return process_result::kContinue;
        }
        Self::UnsetCanTruncateToInt32Inputs_Int32AddWithOverflow(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd(this: *mut Self, node: *mut Int32BitwiseAnd) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_e448::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32BitwiseAnd(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot(this: *mut Self, node: *mut Int32BitwiseNot) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_612d::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32BitwiseNot(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr(this: *mut Self, node: *mut Int32BitwiseOr) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_3944::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32BitwiseOr(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor(this: *mut Self, node: *mut Int32BitwiseXor) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7d95::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32BitwiseXor(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Compare(this: *mut Self, node: *mut Int32Compare) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5b97::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32Compare(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Constant(this: *mut Self, node: *mut Int32Constant) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0c6c::opcode(node as *const NodeTMixin_0c6c)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros(this: *mut Self, node: *mut Int32CountLeadingZeros) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_85fa::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32CountLeadingZeros(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement(this: *mut Self, node: *mut Int32Decrement) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5482::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32Decrement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_df2b8(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Int32DecrementWithOverflow_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_adb8::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32DecrementWithOverflow(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Divide(this: *mut Self, node: *mut Int32Divide) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_41e7::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32Divide(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_0a3a8(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Int32DivideWithOverflow_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_dfc0::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32DivideWithOverflow(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Increment(this: *mut Self, node: *mut Int32Increment) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d9dc::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32Increment(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_79ec0(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Int32IncrementWithOverflow_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_35dc::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32IncrementWithOverflow(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_31021(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Int32ModulusWithOverflow_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7e10::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32ModulusWithOverflow(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply(this: *mut Self, node: *mut Int32Multiply) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_65be::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32Multiply(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_500b::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32MultiplyOverflownBits(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_e3295(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Int32MultiplyWithOverflow_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_02f9::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32MultiplyWithOverflow(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_1a506(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Int32NegateWithOverflow_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_e66e::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32NegateWithOverflow(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft(this: *mut Self, node: *mut Int32ShiftLeft) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_9c14::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32ShiftLeft(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight(this: *mut Self, node: *mut Int32ShiftRight) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_9119::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32ShiftRight(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical(this: *mut Self, node: *mut Int32ShiftRightLogical) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d29e::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32ShiftRightLogical(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract(this: *mut Self, node: *mut Int32Subtract) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_a23f::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            if Self::GetMaxExactValue(this, &raw mut (*node).base.base.base.base.base) > kMaxExactlyRepresentableValue {
                ValueNode::set_can_truncate_to_int32(&raw mut (*node).base.base.base.base.base, false);
                Self::UnsetCanTruncateToInt32Inputs_Int32Subtract(this, node);
                return process_result::kContinue;
            }
            // Otherwise don't unset truncation...
            return process_result::kContinue;
        }
        Self::UnsetCanTruncateToInt32Inputs_Int32Subtract(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_5206e(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Int32SubtractWithOverflow_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5c6a::opcode(&raw const (*node).base.base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            if Self::GetMaxExactValue(this, &raw mut (*node).base.base.base.base.base) > kMaxExactlyRepresentableValue {
                ValueNode::set_can_truncate_to_int32(&raw mut (*node).base.base.base.base.base, false);
                Self::UnsetCanTruncateToInt32Inputs_Int32SubtractWithOverflow(this, node);
                return process_result::kContinue;
            }
            // Otherwise don't unset truncation...
            return process_result::kContinue;
        }
        Self::UnsetCanTruncateToInt32Inputs_Int32SubtractWithOverflow(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean(this: *mut Self, node: *mut Int32ToBoolean) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5270::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32ToBoolean(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(this: *mut Self, node: *mut Int32ToNumber) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_b115::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32ToNumber(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(this: *mut Self, node: *mut Int32ToString) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_8916d(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Int32ToString_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_74c1::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32ToString(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped(this: *mut Self, node: *mut Int32ToUint8Clamped) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_2a5a::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Int32ToUint8Clamped(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant(this: *mut Self, node: *mut IntPtrConstant) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_2698::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean(this: *mut Self, node: *mut IntPtrToBoolean) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6aed::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_IntPtrToBoolean(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(this: *mut Self, node: *mut IntPtrToNumber) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_97d4::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_IntPtrToNumber(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(this: *mut Self, node: *mut LoadContextSlot) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c26d::opcode(node as *const NodeTMixin_c26d)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(this: *mut Self, node: *mut LoadContextSlotNoCells) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_aa42::opcode(node as *const NodeTMixin_aa42)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(this: *mut Self, node: *mut LoadDataViewByteLength) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0335::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_cb68::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(this: *mut Self, node: *mut LoadDictionaryField) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_ddaaf(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_LoadDictionaryField_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_8d49::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_2c3e(this: *mut Self, node: *mut LoadDoubleConstantTypedArrayElement) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_a34f::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_b9fb(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5d44::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_LoadDoubleDataViewElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c9b9::opcode(node as *const NodeTMixin_c9b9)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_LoadDoubleTypedArrayElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength(this: *mut Self, node: *mut LoadEnumCacheLength) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_61c7::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement(this: *mut Self, node: *mut LoadFixedArrayElement) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_a094::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_LoadFixedArrayElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_3438::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_LoadFixedDoubleArrayElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64(this: *mut Self, node: *mut LoadFloat64) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_3479::opcode(node as *const NodeTMixin_3479)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(this: *mut Self, node: *mut LoadGlobal) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_81aa5(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_LoadGlobal_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7fc9::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_61be::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_LoadHoleyFixedDoubleArrayElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32(this: *mut Self, node: *mut LoadInt32) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_e044::opcode(node as *const NodeTMixin_e044)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_9723::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_LoadInt32DataViewElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_c2609(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_LoadNamedFromSuperGeneric_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_e47e::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(this: *mut Self, node: *mut LoadNamedGeneric) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_1dbd9(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_LoadNamedGeneric_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_dcb0::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_148c(this: *mut Self, node: *mut LoadSignedIntConstantTypedArrayElement) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_88d9::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_c14d(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0bb3::opcode(node as *const NodeTMixin_0bb3)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_LoadSignedIntTypedArrayElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField(this: *mut Self, node: *mut LoadTaggedField) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_664d::opcode(node as *const NodeTMixin_664d)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_68a5::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(this: *mut Self, node: *mut LoadTypedArrayLength) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1262::opcode(node as *const NodeTMixin_1262)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_ea1a::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_LoadUint32DataViewElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_3f0f(this: *mut Self, node: *mut LoadUnsignedIntConstantTypedArrayElement) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_552b::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_f0c7(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_9492::opcode(node as *const NodeTMixin_9492)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_LoadUnsignedIntTypedArrayElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LogicalNot(this: *mut Self, node: *mut LogicalNot) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_23d2::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(this: *mut Self, node: *mut MapPrototypeGet) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_625c::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_dbcd::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_MapPrototypeGetInt32Key(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(this: *mut Self, node: *mut MaybeGrowFastElements) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_db4dd(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_MaybeGrowFastElements_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_b4fb::opcode(node as *const NodeTMixin_b4fb)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_MaybeGrowFastElements(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(this: *mut Self, node: *mut MigrateMapIfNeeded) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_15ff7(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_MigrateMapIfNeeded_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6630::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NewConsString(this: *mut Self, node: *mut NewConsString) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_aa26::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_NewConsString(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NumberToString(this: *mut Self, node: *mut NumberToString) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_e883f(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_NumberToString_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7b6b::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(this: *mut Self, node: *mut ObjectIsArray) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_88052(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ObjectIsArray_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_16ed::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Phi(this: *mut Self, node: *mut Phi) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_ValueNode_Phi::opcode(node as *const NodeTMixin_ValueNode_Phi))
        {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument(this: *mut Self, node: *mut ProcessWasmArgument) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_15ef2(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ProcessWasmArgument_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1b6a::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RegisterInput(this: *mut Self, node: *mut RegisterInput) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f8ff::opcode(node as *const NodeTMixin_f8ff)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RestLength(this: *mut Self, node: *mut RestLength) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_61c1::opcode(node as *const NodeTMixin_61c1)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RootConstant(this: *mut Self, node: *mut RootConstant) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_9c34::opcode(node as *const NodeTMixin_9c34)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(this: *mut Self, node: *mut SetKeyedGeneric) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_73ddb(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_SetKeyedGeneric_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1287::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(this: *mut Self, node: *mut SetNamedGeneric) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_cb42c(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_SetNamedGeneric_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7a33::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage(this: *mut Self, node: *mut SetPendingMessage) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_8f71::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(this: *mut Self, node: *mut SetPrototypeHas) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d53d::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiConstant(this: *mut Self, node: *mut SmiConstant) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6a65::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiToString(this: *mut Self, node: *mut SmiToString) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_f7c75(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_SmiToString_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0867::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(this: *mut Self, node: *mut StoreGlobal) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_29de0(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_StoreGlobal_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f79e::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_1f643(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_StoreInArrayLiteralGeneric_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1792::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringAt(this: *mut Self, node: *mut StringAt) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_2883::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_StringAt(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringConcat(this: *mut Self, node: *mut StringConcat) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_060d3(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_StringConcat_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_994c::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringEqual(this: *mut Self, node: *mut StringEqual) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_d7921(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_StringEqual_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4934::opcode(node as *const NodeTMixin_4934)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(this: *mut Self, node: *mut StringIndexOf) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6510::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLength(this: *mut Self, node: *mut StringLength) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_6402::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
    ) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_0e6b6(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_StringLocaleCompareIntl_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_343a::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSlice(this: *mut Self, node: *mut StringSlice) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0dd0::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_StringSlice(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(this: *mut Self, node: *mut StringSubstring) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_442a::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_StringSubstring(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_048f::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedEqual(this: *mut Self, node: *mut TaggedEqual) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_22f1::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedIndexConstant(this: *mut Self, node: *mut TaggedIndexConstant) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f3fd::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedNotEqual(this: *mut Self, node: *mut TaggedNotEqual) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_206f::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(this: *mut Self, node: *mut TestInstanceOf) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_87b78(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_TestInstanceOf_Lambda_128 { this_: this },
        );
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_553ae(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_TestInstanceOf_Lambda_133 { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_2c30::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf(this: *mut Self, node: *mut TestTypeOf) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f7ce::opcode(node as *const NodeTMixin_f7ce)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable(this: *mut Self, node: *mut TestUndetectable) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_56eb::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(this: *mut Self, node: *mut ToBoolean) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_8f34::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(this: *mut Self, node: *mut ToBooleanLogicalNot) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_b35d::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_b24aa(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ToName_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_7215::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(this: *mut Self, node: *mut ToNumberOrNumeric) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_2adf1(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_ToNumberOrNumeric_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_8367::opcode(node as *const NodeTMixin_8367)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToObject(this: *mut Self, node: *mut ToObject) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_645bb(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ToObject_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_e486::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToString(this: *mut Self, node: *mut ToString) -> ProcessResult {
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_ed5f9(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ToString_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_b6fb::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(this: *mut Self, node: *mut TransitionElementsKind) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_02b5::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_64e0(this: *mut Self, node: *mut TruncateCheckedNumberAsSafeIntToInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_bfe9d(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_64e0_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f11a::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_7390(this: *mut Self, node: *mut TruncateCheckedNumberOrOddballToInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_9bf8b(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base),
            &mut PropagateTruncationProcessor_Process_7390_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_fc16::opcode(node as *const NodeTMixin_fc16)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
    ) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_ec687(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_TruncateFloat64AsSafeIntToInt32_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_8254::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_TruncateFloat64AsSafeIntToInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_0de8(this: *mut Self, node: *mut TruncateHoleyFloat64AsSafeIntToInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_46547(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_0de8_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_8153::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_875b(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32(this: *mut Self, node: *mut TruncateUint32ToInt32) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1fc1::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_TruncateUint32ToInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ec24(this: *mut Self, node: *mut TruncateUnsafeNumberAsSafeIntToInt32) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_1beec(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ec24_Lambda { this_: this },
        );
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f255::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_1101(this: *mut Self, node: *mut TruncateUnsafeNumberOrOddballToInt32) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0df8::opcode(node as *const NodeTMixin_0df8)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant(this: *mut Self, node: *mut TrustedConstant) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4b6e::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant(this: *mut Self, node: *mut Uint32Constant) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_37b8::opcode(node as *const NodeTMixin_37b8)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(this: *mut Self, node: *mut Uint32ToNumber) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_ccae::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Uint32ToNumber(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped(this: *mut Self, node: *mut Uint32ToUint8Clamped) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_d627::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_Uint32ToUint8Clamped(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_ecd6::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_UnsafeFloat64ToHoleyFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_1bcb::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_UnsafeHoleyFloat64ToFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32(this: *mut Self, node: *mut UnsafeInt32ToUint32) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_550a::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_UnsafeInt32ToUint32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c896::opcode(node as *const NodeTMixin_c896)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_3bf9(this: *mut Self, node: *mut UnsafeNumberOrOddballToHoleyFloat64) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_043e::opcode(node as *const NodeTMixin_043e)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(this: *mut Self, node: *mut UnsafeNumberToFloat64) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_4dd4::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(this: *mut Self, node: *mut UnsafeSmiTagFloat64) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_22f7::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_UnsafeSmiTagFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f5fe::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_UnsafeSmiTagHoleyFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(this: *mut Self, node: *mut UnsafeSmiTagInt32) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_f6a1::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_UnsafeSmiTagInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_a446::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_UnsafeSmiTagIntPtr(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(this: *mut Self, node: *mut UnsafeSmiTagUint32) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_9077::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_UnsafeSmiTagUint32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag(this: *mut Self, node: *mut UnsafeSmiUntag) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_0057::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper(this: *mut Self, node: *mut UnwrapStringWrapper) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_613f::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(this: *mut Self, node: *mut UpdateJSArrayLength) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_5750::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        Self::UnsetCanTruncateToInt32Inputs_UpdateJSArrayLength(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_VirtualObject(this: *mut Self, node: *mut VirtualObject) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_2d64::opcode(node as *const NodeTMixin_2d64)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(this: *mut Self, node: *mut WeakMapPrototypeGet) -> ProcessResult {
        if IsInt32BitwiseBinaryOperationNode(NodeTMixin_c783::opcode(&raw const (*node).base.base)) {
            return process_result::kContinue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Int32DecrementWithOverflow_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedInt32ToUint32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ExtendPropertiesBackingStore_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_0de8_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_BigIntBinaryOperation_Lambda_128 {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Int32IncrementWithOverflow_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedSmiTagInt32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedSmiTagIntPtr_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Int32AddWithOverflow_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Int32MultiplyWithOverflow_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Int32NegateWithOverflow_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ProcessWasmArgument_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_7390_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedNumberOrOddballToFloat64_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedIntPtrToUint32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedInternalizedString_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedHoleyFloat64ToInt32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedSmiIncrement_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedSmiTagFloat64_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Int32AbsWithOverflow_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedSmiSizedInt32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_MaybeGrowFastElements_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_233a_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedNumberToFloat64_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedObjectToIndex_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedSmiTagHoleyFloat64_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_aa81_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_TestInstanceOf_Lambda_128 {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_AllocateElementsArray_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_90cd_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_TruncateFloat64AsSafeIntToInt32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CallKnownBuiltin_Lambda_128 {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Int32ModulusWithOverflow_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedNumberToInt32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_64e0_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Float64SpeculateSafeAdd_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedIntPtrToInt32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedSmiTagUint32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedFloat64ToInt32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_MigrateMapIfNeeded_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedFloat64ToSmiSizedInt32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedHoleyFloat64ToUint32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedSmiUntag_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ec24_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedFloat64ToUint32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Int32SubtractWithOverflow_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Call_Lambda_128 {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedUint32ToInt32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Int32DivideWithOverflow_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedHoleyFloat64ToFloat64_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckedSmiDecrement_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

impl PropagateTruncationProcessor_Process_AllocateElementsArray_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_BigIntBinaryOperation_Lambda_128 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Call_Lambda_128 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CallKnownBuiltin_Lambda_128 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedFloat64ToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedFloat64ToSmiSizedInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedFloat64ToUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedHoleyFloat64ToFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedHoleyFloat64ToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_233a_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedHoleyFloat64ToUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedInt32ToUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedIntPtrToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedIntPtrToUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedInternalizedString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedNumberOrOddballToFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_90cd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_aa81_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedNumberToFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedNumberToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedObjectToIndex_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedSmiDecrement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedSmiIncrement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedSmiSizedInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedSmiTagFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedSmiTagHoleyFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedSmiTagInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedSmiTagIntPtr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedSmiTagUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedSmiUntag_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckedUint32ToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ExtendPropertiesBackingStore_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Float64SpeculateSafeAdd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Int32AbsWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Int32AddWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Int32DecrementWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Int32DivideWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Int32IncrementWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Int32ModulusWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Int32MultiplyWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Int32NegateWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Int32SubtractWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_MaybeGrowFastElements_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_MigrateMapIfNeeded_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ProcessWasmArgument_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_TestInstanceOf_Lambda_128 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_64e0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_7390_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_TruncateFloat64AsSafeIntToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_0de8_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ec24_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CallRuntime_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Construct_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericStrictEqual_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericShiftRightLogical_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_DeleteProperty_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CreateShallowObjectLiteral_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_DefineNamedOwnGeneric_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Int32ToString_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericEqual_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CallBuiltin_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericModulus_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericBitwiseNot_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CreateShallowArrayLiteral_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CallForwardVarargs_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CreateRegExpLiteral_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericMultiply_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Call_Lambda_133 {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericGreaterThan_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_FastCreateClosure_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_StoreGlobal_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericNegate_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericIncrement_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericExponentiate_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericDecrement_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_StringLocaleCompareIntl_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericBitwiseXor_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ToObject_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericShiftLeft_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CallKnownApiFunction_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Float64ToString_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckDerivedConstructResult_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CreateFunctionContext_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GetKeyedGeneric_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericDivide_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CallKnownJSFunction_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GetIterator_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_LoadDictionaryField_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CallKnownBuiltin_Lambda_133 {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_SmiToString_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericBitwiseOr_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ConstructForwardVarargs_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericLessThanOrEqual_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ToString_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_SetNamedGeneric_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_NumberToString_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ConstructWithSpread_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericAdd_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ToName_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_LoadNamedFromSuperGeneric_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericShiftRight_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericLessThan_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ForInNext_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_SetKeyedGeneric_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CallSelf_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_StringEqual_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericGreaterThanOrEqual_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_DefineKeyedOwnGeneric_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_LoadGlobal_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CallWithArrayLike_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ToNumberOrNumeric_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_TestInstanceOf_Lambda_133 {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ObjectIsArray_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CreateArrayLiteral_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericSubtract_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_LoadNamedGeneric_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_BigIntBinaryOperation_Lambda_133 {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CreateObjectLiteral_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_StringConcat_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_StoreInArrayLiteralGeneric_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CallWithSpread_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_HasInPrototypeChain_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GetTemplateObject_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_GenericBitwiseAnd_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

impl PropagateTruncationProcessor_Process_BigIntBinaryOperation_Lambda_133 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Call_Lambda_133 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CallBuiltin_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CallForwardVarargs_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CallKnownApiFunction_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CallKnownBuiltin_Lambda_133 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CallKnownJSFunction_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CallRuntime_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CallSelf_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CallWithArrayLike_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CallWithSpread_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckDerivedConstructResult_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Construct_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ConstructForwardVarargs_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ConstructWithSpread_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CreateArrayLiteral_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CreateFunctionContext_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CreateObjectLiteral_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CreateRegExpLiteral_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CreateShallowArrayLiteral_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CreateShallowObjectLiteral_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_DefineKeyedOwnGeneric_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_DefineNamedOwnGeneric_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_DeleteProperty_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_FastCreateClosure_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Float64ToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ForInNext_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericAdd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericBitwiseAnd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericBitwiseNot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericBitwiseOr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericBitwiseXor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericDecrement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericDivide_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericExponentiate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericGreaterThan_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericGreaterThanOrEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericIncrement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericLessThan_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericLessThanOrEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericModulus_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericMultiply_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericNegate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericShiftLeft_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericShiftRight_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericShiftRightLogical_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericStrictEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GenericSubtract_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GetIterator_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GetKeyedGeneric_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_GetTemplateObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_HasInPrototypeChain_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Int32ToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_LoadDictionaryField_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_LoadGlobal_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_LoadNamedFromSuperGeneric_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_LoadNamedGeneric_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_NumberToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ObjectIsArray_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_SetKeyedGeneric_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_SetNamedGeneric_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_SmiToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_StoreGlobal_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_StoreInArrayLiteralGeneric_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_StringConcat_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_StringEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_StringLocaleCompareIntl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_TestInstanceOf_Lambda_133 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ToName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ToNumberOrNumeric_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ToObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64_ptr(this: *mut Self, node: *mut ChangeInt32ToFloat64) -> ProcessResult {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base) {
            Self::UnsetCanTruncateToInt32Inputs_ChangeInt32ToFloat64(this, node);
        }
        process_result::kContinue
    }

    // Non-value nodes.
    #[inline]
    pub unsafe fn Process_Abort(this: *mut Self, node: *mut Abort) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertInt32(this: *mut Self, node: *mut AssertInt32) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_AssertInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled(this: *mut Self, node: *mut AssertPeeled) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64(this: *mut Self, node: *mut AssertRangeFloat64) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_AssertRangeFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32(this: *mut Self, node: *mut AssertRangeInt32) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_AssertRangeInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(this: *mut Self, node: *mut AssumeMap) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeType(this: *mut Self, node: *mut AssumeType) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64Compare(this: *mut Self, node: *mut BranchIfFloat64Compare) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_BranchIfFloat64Compare(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsHole(this: *mut Self, node: *mut BranchIfFloat64IsHole) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_BranchIfFloat64IsHole(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_BranchIfFloat64IsUndefinedOrHole(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_BranchIfFloat64ToBooleanTrue(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_d5a6(this: *mut Self, node: *mut BranchIfHoleyFloat64ToBooleanTrue) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_9799(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32BitwiseAndNonZero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_BranchIfInt32BitwiseAndNonZero(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32Compare(this: *mut Self, node: *mut BranchIfInt32Compare) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_BranchIfInt32Compare(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_BranchIfInt32ToBooleanTrue(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfIntPtrToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_BranchIfIntPtrToBooleanTrue(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfJSReceiver(this: *mut Self, node: *mut BranchIfJSReceiver) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfReferenceEqual(this: *mut Self, node: *mut BranchIfReferenceEqual) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfRootConstant(this: *mut Self, node: *mut BranchIfRootConstant) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfSmi(this: *mut Self, node: *mut BranchIfSmi) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue(this: *mut Self, node: *mut BranchIfToBooleanTrue) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfTypedArrayBounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_BranchIfTypedArrayBounds(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUint32Compare(this: *mut Self, node: *mut BranchIfUint32Compare) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_BranchIfUint32Compare(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndefinedOrNull(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndetectable(this: *mut Self, node: *mut BranchIfUndetectable) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_c2a56(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckCacheIndicesNotCleared_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckCacheIndicesNotCleared(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_ae0a3(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckDetectableCallable_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue(this: *mut Self, node: *mut CheckDynamicValue) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_5b785(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckDynamicValue_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi(this: *mut Self, node: *mut CheckFloat64IsSmi) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_ba15a(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckFloat64IsSmi_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckFloat64IsSmi(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(this: *mut Self, node: *mut CheckFloat64SameValue) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_201ef(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckFloat64SameValue_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckFloat64SameValue(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject(this: *mut Self, node: *mut CheckHeapObject) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_76150(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckHeapObject_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi(this: *mut Self, node: *mut CheckHoleyFloat64IsSmi) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_bc1d4(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckHoleyFloat64IsSmi_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckHoleyFloat64IsSmi(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_4413(this: *mut Self, node: *mut CheckHoleyFloat64NotHoleOrUndefined) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_c89eb(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_4413_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_64ab(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(this: *mut Self, node: *mut CheckHomomorphicMap) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_3d715(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckHomomorphicMap_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(this: *mut Self, node: *mut CheckInstanceType) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_8f896(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckInstanceType_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(this: *mut Self, node: *mut CheckInt32Condition) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_976ea(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckInt32Condition_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckInt32Condition(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(this: *mut Self, node: *mut CheckInt32IsSmi) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_caac2(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckInt32IsSmi_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckInt32IsSmi(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi(this: *mut Self, node: *mut CheckIntPtrIsSmi) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_3bb74(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckIntPtrIsSmi_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckIntPtrIsSmi(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(this: *mut Self, node: *mut CheckJSDataViewBounds) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_80f0a(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckJSDataViewBounds_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckJSDataViewBounds(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_71e65(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckJSReceiverOrNullOrUndefined_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(this: *mut Self, node: *mut CheckMaglevType) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(this: *mut Self, node: *mut CheckMaps) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_44681(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckMaps_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_53561(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckMapsWithAlreadyLoadedMap_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(this: *mut Self, node: *mut CheckMapsWithMigration) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_d5b68(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckMapsWithMigration_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_ca579(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckMapsWithMigrationAndDeopt_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole(this: *mut Self, node: *mut CheckNotHole) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_b8e5c(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckNotHole_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined(this: *mut Self, node: *mut CheckNotUndefined) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_c2187(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckNotUndefined_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(this: *mut Self, node: *mut CheckNumber) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_dab26(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckNumber_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(this: *mut Self, node: *mut CheckSmi) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_18d8e(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckSmi_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckString(this: *mut Self, node: *mut CheckString) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_fe195(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckString_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(this: *mut Self, node: *mut CheckStringOrOddball) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_8b29c(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckStringOrOddball_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_421ab(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckStringOrStringWrapper_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(this: *mut Self, node: *mut CheckSymbol) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_da318(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckSymbol_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds(this: *mut Self, node: *mut CheckTypedArrayBounds) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_a4272(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckTypedArrayBounds_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckTypedArrayBounds(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid(this: *mut Self, node: *mut CheckTypedArrayValid) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_c01c9(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckTypedArrayValid_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi(this: *mut Self, node: *mut CheckUint32IsSmi) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_a5407(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckUint32IsSmi_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckUint32IsSmi(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValue(this: *mut Self, node: *mut CheckValue) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_a2382(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckValue_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(this: *mut Self, node: *mut CheckValueEqualsInt32) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_f67a2(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckValueEqualsInt32_Lambda { this_: this },
        );
        Self::UnsetCanTruncateToInt32Inputs_CheckValueEqualsInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(this: *mut Self, node: *mut CheckValueEqualsString) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_5b5d5(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckValueEqualsString_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump(this: *mut Self, node: *mut CheckpointedJump) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_546ae(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_CheckpointedJump_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstantGapMove(this: *mut Self, node: *mut ConstantGapMove) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DebugBreak(this: *mut Self, node: *mut DebugBreak) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Deopt(this: *mut Self, node: *mut Deopt) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_7ed53(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Deopt_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(this: *mut Self, node: *mut FulfillPromise) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_75e9e(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_FunctionEntryStackCheck_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GapMove(this: *mut Self, node: *mut GapMove) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore(this: *mut Self, node: *mut GeneratorStore) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_95263(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_HandleNoHeapWritesInterrupt_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Jump(this: *mut Self, node: *mut Jump) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop(this: *mut Self, node: *mut JumpLoop) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_f659c(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_JumpLoop_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_72829(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ReduceInterruptBudgetForLoop_Lambda_183 { this_: this },
        );
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_1ca86(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ReduceInterruptBudgetForLoop_Lambda_188 { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Retain(this: *mut Self, node: *mut Retain) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Return(this: *mut Self, node: *mut Return) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_7f12(this: *mut Self, node: *mut SetContinuationPreservedEmbedderData) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_d8d36(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_StoreContextSlotWithWriteBarrier_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_727c(this: *mut Self, node: *mut StoreDoubleConstantTypedArrayElement) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_9c9a(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_StoreDoubleDataViewElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_StoreDoubleTypedArrayElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_140a(this: *mut Self, node: *mut StoreFixedArrayElementNoWriteBarrier) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_0b3f(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ffe6(this: *mut Self, node: *mut StoreFixedArrayElementWithWriteBarrier) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_99e8(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_StoreFixedDoubleArrayElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_StoreFixedDoubleArrayHole(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_8e36(this: *mut Self, node: *mut StoreFixedHoleyDoubleArrayElement) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_e275(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64(this: *mut Self, node: *mut StoreFloat64) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_StoreFloat64(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_StoreFloat64ContextCell(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32(this: *mut Self, node: *mut StoreInt32) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_StoreInt32(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(this: *mut Self, node: *mut StoreInt32ContextCell) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_StoreInt32ContextCell(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_StoreInt32DataViewElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_b3ce(this: *mut Self, node: *mut StoreIntConstantTypedArrayElement) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_2696(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_StoreIntTypedArrayElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreMap(this: *mut Self, node: *mut StoreMap) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(this: *mut Self, node: *mut StoreSmiContextCell) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_28c8(this: *mut Self, node: *mut StoreTrustedPointerFieldWithWriteBarrier) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Switch(this: *mut Self, node: *mut Switch) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_Switch(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw(this: *mut Self, node: *mut Throw) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_5292a(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_Throw_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(this: *mut Self, node: *mut ThrowIfNotCallable) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_2ee0a(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ThrowIfNotCallable_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_34c2f(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ThrowIfNotSuperConstructor_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_d37f8(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ThrowReferenceErrorIfTdzHole_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_16aa(this: *mut Self, node: *mut ThrowSuperAlreadyCalledIfNotTdzHole) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_ef146(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_16aa_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_d6718(
            NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_ThrowSuperNotCalledIfTdzHole_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        Self::UnsetCanTruncateToInt32Inputs_TransitionAndStoreArrayElement(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_22e7e(
            NodeBase::eager_deopt_info(&raw mut (*node).base.base.base.base.base),
            &mut PropagateTruncationProcessor_Process_TransitionElementsKindOrCheckMap_Lambda { this_: this },
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Trap(this: *mut Self, node: *mut Trap) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert(this: *mut Self, node: *mut TurbofanStaticAssert) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckStringOrStringWrapper_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckTypedArrayBounds_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_JumpLoop_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckHomomorphicMap_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckInt32Condition_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckHoleyFloat64IsSmi_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ReduceInterruptBudgetForLoop_Lambda_183 {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckDetectableCallable_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckStringOrOddball_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_TransitionElementsKindOrCheckMap_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckValue_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckUint32IsSmi_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckSmi_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckString_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_4413_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckNumber_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckMapsWithMigrationAndDeopt_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckInstanceType_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckFloat64SameValue_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckNotUndefined_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckDynamicValue_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckJSReceiverOrNullOrUndefined_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckValueEqualsString_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckpointedJump_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckMapsWithAlreadyLoadedMap_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckInt32IsSmi_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Deopt_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckSymbol_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckValueEqualsInt32_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckNotHole_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckTypedArrayValid_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckMapsWithMigration_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckCacheIndicesNotCleared_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckHeapObject_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckJSDataViewBounds_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckFloat64IsSmi_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckIntPtrIsSmi_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_CheckMaps_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

impl PropagateTruncationProcessor_Process_CheckCacheIndicesNotCleared_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckDetectableCallable_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckDynamicValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckFloat64IsSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckFloat64SameValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckHeapObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckHoleyFloat64IsSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_4413_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckHomomorphicMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckInstanceType_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckInt32Condition_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckInt32IsSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckIntPtrIsSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckJSDataViewBounds_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckJSReceiverOrNullOrUndefined_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckMaps_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckMapsWithAlreadyLoadedMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckMapsWithMigration_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckMapsWithMigrationAndDeopt_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckNotHole_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckNotUndefined_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckNumber_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckStringOrOddball_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckStringOrStringWrapper_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckSymbol_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckTypedArrayBounds_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckTypedArrayValid_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckUint32IsSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckValueEqualsInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckValueEqualsString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_CheckpointedJump_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Deopt_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_JumpLoop_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ReduceInterruptBudgetForLoop_Lambda_183 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_TransitionElementsKindOrCheckMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_StoreContextSlotWithWriteBarrier_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ThrowIfNotCallable_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ThrowSuperNotCalledIfTdzHole_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_16aa_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ThrowIfNotSuperConstructor_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_HandleNoHeapWritesInterrupt_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_FunctionEntryStackCheck_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_Throw_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ReduceInterruptBudgetForLoop_Lambda_188 {
    pub this_: *mut PropagateTruncationProcessor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_Process_ThrowReferenceErrorIfTdzHole_Lambda {
    pub this_: *mut PropagateTruncationProcessor,
}

impl PropagateTruncationProcessor_Process_FunctionEntryStackCheck_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_HandleNoHeapWritesInterrupt_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ReduceInterruptBudgetForLoop_Lambda_188 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_StoreContextSlotWithWriteBarrier_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_Throw_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ThrowIfNotCallable_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ThrowIfNotSuperConstructor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ThrowReferenceErrorIfTdzHole_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_16aa_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor_Process_ThrowSuperNotCalledIfTdzHole_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        PropagateTruncationProcessor::UnsetCanTruncateToInt32ForDeoptFrameInput((*this).this_, node);
    }
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn Process_Identity_ptr(this: *mut Self, node: *mut Identity) -> ProcessResult {
        Self::ProcessSingleInputSpecialNode(this, &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue_ptr(this: *mut Self, node: *mut ReturnedValue) -> ProcessResult {
        Self::ProcessSingleInputSpecialNode(this, &raw mut (*node).base.base)
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Dead) -> ProcessResult { process_result::kContinue }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
    ) -> ProcessResult {
        // We can always truncate the input of this node.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
    ) -> ProcessResult {
        // We can always truncate the input of this node.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32_ptr(this: *mut Self, node: *mut UnsafeFloat64ToInt32) -> ProcessResult {
        // We can always truncate the input of this node.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) -> ProcessResult {
        // We can always truncate the input of this node.
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UnwrapForTruncation(mut node: *mut ValueNode) -> *mut ValueNode {
        node = ValueNode::UnwrapIdentities(node);
        if NodeBase::Is_ChangeInt32ToFloat64(&raw const (*node).base.base) {
            return ValueNode::UnwrapIdentities(NodeBase::input_node(&raw mut (*node).base.base, 0));
        }
        node
    }

    #[inline]
    pub unsafe fn IsTruncatableAdditiveOperation(node: *mut ValueNode) -> bool {
        ValueNode::can_truncate_to_int32(node) && IsAdditiveOperation(NodeBase::opcode(&raw const (*node).base.base))
    }

    // Largest absolute value an input can hold, as an operand of `user_opcode`.
    #[inline]
    pub unsafe fn GetMaxExactInputValue(user_opcode: Opcode, mut node: *mut ValueNode) -> isize {
        node = Self::UnwrapForTruncation(node);
        let constant = NodeBase::TryCast_Float64Constant(&raw mut (*node).base.base);
        if !constant.is_null() {
            return GetMaxExactValueOfRange(ValueNode::GetStaticRange(&raw const (*constant).base.base.base.base));
        }
        // A multiply this pass truncates keeps only the low 32 bits of a product
        // that its own safe integer check bounds by 2^53, so charge the product.
        if (NodeBase::opcode(&raw const (*node).base.base) == opcode::kInt32MultiplyWithOverflow
            || NodeBase::opcode(&raw const (*node).base.base) == opcode::kFloat64Multiply)
            && ValueNode::can_truncate_to_int32(node)
        {
            return GetMaxExactValueOfRange(Range::Mul(
                RefinedInputRange(NodeBase::input_node(&raw mut (*node).base.base, 0)),
                RefinedInputRange(NodeBase::input_node(&raw mut (*node).base.base, 1)),
            ));
        }
        if ValueNode::is_int32(node) || ValueNode::is_uint32(node) {
            return kMaxUInt32 as isize;
        }
        // An operand the pass leaves untruncated has nothing truncated below it
        // either, since refusing a node also refuses everything it is computed
        // from, so its static range still describes the value it holds.
        let mut max_abs_value = GetMaxExactValueOfRange(ValueNode::GetStaticRange(node));
        if user_opcode == opcode::kFloat64SpeculateSafeAdd {
            // Speculative truncation reaches a Float64 operand through a conversion
            // that range checks it against the additive safe integer feedback range,
            // so that check bounds it too.
            max_abs_value = max_abs_value.min(-kMinAdditiveSafeIntegerFeedback);
        }
        max_abs_value
    }

    // Largest absolute value this node can reach before truncation wraps it.
    // Addition composes linearly, so looking through every truncatable
    // addition down to the operands they are built from, and summing those,
    // bounds the whole subgraph and with it every intermediate the pass never
    // checks.
    #[inline]
    pub unsafe fn GetMaxExactValue(this: *mut Self, root: *mut ValueNode) -> isize {
        // Anything above the largest exactly representable value is
        // indistinguishable for our purposes, so saturate there rather than risk
        // overflowing the sum.
        let add_saturated = PropagateTruncationProcessor_GetMaxExactValue_Lambda { _empty: 0 };
        // The additions walked here are acyclic: a value cycle passes through a
        // Phi, and a Phi is not an additive operation, so it ends the walk as an
        // operand.
        rt::large!(stack, SmallVector_ValueNode_ptr_16);
        SmallVector_ValueNode_ptr_16::ctor_initializer_list_ValueNode_ptr(
            stack,
            initializer_list_ValueNode_ptr {
                __begin_: &[root] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
            rt::zeroed!(allocator_ValueNode_ptr),
        );
        let _stack = rt::guard(stack);
        while !SmallVector_ValueNode_ptr_16::empty(stack) {
            let mut node = *SmallVector_ValueNode_ptr_16::back(stack);
            if raw_hash_set_f401::contains_ValueNode_ptr(
                &raw const (*this).max_exact_value_.base.base.base,
                &raw const node,
            ) {
                SmallVector_ValueNode_ptr_16::pop_back(stack, 1);
                continue;
            }
            // Resolve first: queue up every operand still missing a bound, and come
            // back to this node once they all have one.
            let mut has_pending_input: bool = false;
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*node).base.base) {
                let input = Self::UnwrapForTruncation(NodeBase::input_node(&raw mut (*node).base.base, i));
                if Self::IsTruncatableAdditiveOperation(input)
                    && !raw_hash_set_f401::contains_ValueNode_ptr(
                        &raw const (*this).max_exact_value_.base.base.base,
                        &raw const input,
                    )
                {
                    SmallVector_ValueNode_ptr_16::push_back(stack, input);
                    has_pending_input = true;
                }
                i = i.wrapping_add(1);
            }
            if has_pending_input {
                continue;
            }
            // Every operand is bounded now, so this node's bound is their sum.
            let mut max_abs_value: isize = 0;
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*node).base.base) {
                let input = Self::UnwrapForTruncation(NodeBase::input_node(&raw mut (*node).base.base, i));
                max_abs_value = PropagateTruncationProcessor_GetMaxExactValue_Lambda::call(
                    &raw const add_saturated,
                    max_abs_value,
                    if Self::IsTruncatableAdditiveOperation(input) {
                        *raw_hash_map_2057::at_ValueNode_ptr_5ede(
                            &raw mut (*this).max_exact_value_.base.base,
                            &raw const input,
                        )
                    } else {
                        Self::GetMaxExactInputValue(NodeBase::opcode(&raw const (*node).base.base), input)
                    },
                );
                i = i.wrapping_add(1);
            }
            SmallVector_ValueNode_ptr_16::pop_back(stack, 1);
            raw_hash_set_f401::emplace_ValueNode_ptr_ref_isize_ref_0(
                &raw mut (*this).max_exact_value_.base.base.base,
                &raw mut node,
                &raw mut max_abs_value,
            );
        }
        *raw_hash_map_2057::at_ValueNode_ptr_5ede(&raw mut (*this).max_exact_value_.base.base, &raw const root)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor_GetMaxExactValue_Lambda {
    pub _empty: u8,
}

impl PropagateTruncationProcessor_GetMaxExactValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: isize, b: isize) -> isize {
        if a > kMaxExactlyRepresentableValue.wrapping_sub(b) {
            return kMaxSaturatedValue;
        }
        a.wrapping_add(b)
    }
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_AllocateElementsArray_0(
        this: *mut Self,
        node: *mut AllocateElementsArray,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(&raw mut (*node).base.base, 0).node(), false);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_AssertInt32_0(this: *mut Self, node: *mut AssertInt32) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_AssertInt32_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_AssertInt32_1(this: *mut Self, node: *mut AssertInt32) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_AssertRangeFloat64_0(
        this: *mut Self,
        node: *mut AssertRangeFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_AssertRangeInt32_0(
        this: *mut Self,
        node: *mut AssertRangeInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfFloat64Compare_0(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfFloat64Compare_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfFloat64Compare_1(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfFloat64IsHole_0(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_feed(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfFloat64ToBooleanTrue_0(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_b3b9(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfInt32BitwiseAndNonZero_0(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfInt32Compare_0(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfInt32Compare_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfInt32Compare_1(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfInt32ToBooleanTrue_0(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfIntPtrToBooleanTrue_0(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfTypedArrayBounds_0(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfTypedArrayBounds_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfTypedArrayBounds_1(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfUint32Compare_0(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfUint32Compare_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfUint32Compare_1(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_BuiltinStringFromCharCode_0(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_ed77(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_6ee9(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_6ee9(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_ChangeFloat64ToHoleyFloat64_0(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_ChangeInt32ToFloat64_0(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_ChangeInt32ToHoleyFloat64_0(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_ChangeIntPtrToFloat64_0(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_ChangeUint32ToFloat64_0(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_ChangeUint32ToHoleyFloat64_0(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckCacheIndicesNotCleared_0(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckCacheIndicesNotCleared_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckCacheIndicesNotCleared_1(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckFloat64IsSmi_0(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckFloat64SameValue_0(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckHoleyFloat64IsSmi_0(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_a3d7(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckInt32Condition_0(
        this: *mut Self,
        node: *mut CheckInt32Condition,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckInt32Condition_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckInt32Condition_1(
        this: *mut Self,
        node: *mut CheckInt32Condition,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckInt32IsSmi_0(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckIntPtrIsSmi_0(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckJSDataViewBounds_0(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckJSDataViewBounds_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckJSDataViewBounds_1(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckTypedArrayBounds_0(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckTypedArrayBounds_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckTypedArrayBounds_1(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckUint32IsSmi_0(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckValueEqualsInt32_0(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedFloat64ToInt32_0(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedFloat64ToSmiSizedInt32_0(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedFloat64ToUint32_0(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedHoleyFloat64ToFloat64_0(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedHoleyFloat64ToInt32_0(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_7a23(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedHoleyFloat64ToUint32_0(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedInt32ToUint32_0(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedIntPtrToInt32_0(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedIntPtrToUint32_0(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiSizedInt32_0(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiTagFloat64_0(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiTagHoleyFloat64_0(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiTagInt32_0(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiTagIntPtr_0(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiTagUint32_0(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CheckedUint32ToInt32_0(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_CreateFastArrayElements_0(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Abs_0(this: *mut Self, node: *mut Float64Abs) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Add_0(this: *mut Self, node: *mut Float64Add) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Add_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Add_1(this: *mut Self, node: *mut Float64Add) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Compare_0(
        this: *mut Self,
        node: *mut Float64Compare,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Compare_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Compare_1(
        this: *mut Self,
        node: *mut Float64Compare,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64CountLeadingZeros_0(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Divide_0(this: *mut Self, node: *mut Float64Divide) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Divide_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Divide_1(this: *mut Self, node: *mut Float64Divide) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Exponentiate_0(
        this: *mut Self,
        node: *mut Float64Exponentiate,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Exponentiate_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Exponentiate_1(
        this: *mut Self,
        node: *mut Float64Exponentiate,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Ieee754Binary_0(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(&raw mut (*node).base.base, 0).node(), false);
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Ieee754Binary_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Ieee754Binary_1(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(&raw mut (*node).base.base, 1).node(), false);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Ieee754Unary_0(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(&raw mut (*node).base.base, 0).node(), false);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Max_0(this: *mut Self, node: *mut Float64Max) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Max_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Max_1(this: *mut Self, node: *mut Float64Max) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Min_0(this: *mut Self, node: *mut Float64Min) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Min_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Min_1(this: *mut Self, node: *mut Float64Min) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Modulus_0(
        this: *mut Self,
        node: *mut Float64Modulus,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Modulus_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Modulus_1(
        this: *mut Self,
        node: *mut Float64Modulus,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Multiply_0(
        this: *mut Self,
        node: *mut Float64Multiply,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Multiply_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Multiply_1(
        this: *mut Self,
        node: *mut Float64Multiply,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Negate_0(this: *mut Self, node: *mut Float64Negate) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Round_0(this: *mut Self, node: *mut Float64Round) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(&raw mut (*node).base.base, 0).node(), false);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64RoundToFloat32_0(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64SameValue_0(
        this: *mut Self,
        node: *mut Float64SameValue,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64SameValue_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64SameValue_1(
        this: *mut Self,
        node: *mut Float64SameValue,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64SpeculateSafeAdd_0(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64SpeculateSafeAdd_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64SpeculateSafeAdd_1(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Sqrt_0(this: *mut Self, node: *mut Float64Sqrt) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Subtract_0(
        this: *mut Self,
        node: *mut Float64Subtract,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Subtract_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64Subtract_1(
        this: *mut Self,
        node: *mut Float64Subtract,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64ToBoolean_0(
        this: *mut Self,
        node: *mut Float64ToBoolean,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64ToSilencedFloat64_0(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64ToString_0(
        this: *mut Self,
        node: *mut Float64ToString,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64ToTagged_0(
        this: *mut Self,
        node: *mut Float64ToTagged,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Float64ToUint8Clamped_0(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_HoleyFloat64IsUndefinedOrHole_0(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_HoleyFloat64ToTagged_0(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32AbsWithOverflow_0(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Add_0(this: *mut Self, node: *mut Int32Add) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Add_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Add_1(this: *mut Self, node: *mut Int32Add) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32AddWithOverflow_0(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32AddWithOverflow_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32AddWithOverflow_1(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseAnd_0(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseAnd_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseAnd_1(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseNot_0(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseOr_0(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseOr_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseOr_1(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseXor_0(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseXor_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseXor_1(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Compare_0(this: *mut Self, node: *mut Int32Compare) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Compare_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Compare_1(this: *mut Self, node: *mut Int32Compare) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32CountLeadingZeros_0(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Decrement_0(
        this: *mut Self,
        node: *mut Int32Decrement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32DecrementWithOverflow_0(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Divide_0(this: *mut Self, node: *mut Int32Divide) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Divide_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Divide_1(this: *mut Self, node: *mut Int32Divide) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32DivideWithOverflow_0(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32DivideWithOverflow_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32DivideWithOverflow_1(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Increment_0(
        this: *mut Self,
        node: *mut Int32Increment,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32IncrementWithOverflow_0(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ModulusWithOverflow_0(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ModulusWithOverflow_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ModulusWithOverflow_1(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Multiply_0(this: *mut Self, node: *mut Int32Multiply) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Multiply_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Multiply_1(this: *mut Self, node: *mut Int32Multiply) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32MultiplyOverflownBits_0(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32MultiplyOverflownBits_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32MultiplyOverflownBits_1(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32MultiplyWithOverflow_0(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32MultiplyWithOverflow_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32MultiplyWithOverflow_1(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32NegateWithOverflow_0(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftLeft_0(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftLeft_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftLeft_1(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftRight_0(
        this: *mut Self,
        node: *mut Int32ShiftRight,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftRight_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftRight_1(
        this: *mut Self,
        node: *mut Int32ShiftRight,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftRightLogical_0(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftRightLogical_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftRightLogical_1(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Subtract_0(this: *mut Self, node: *mut Int32Subtract) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Subtract_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32Subtract_1(this: *mut Self, node: *mut Int32Subtract) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32SubtractWithOverflow_0(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32SubtractWithOverflow_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32SubtractWithOverflow_1(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ToBoolean_0(
        this: *mut Self,
        node: *mut Int32ToBoolean,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ToNumber_0(this: *mut Self, node: *mut Int32ToNumber) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ToString_0(this: *mut Self, node: *mut Int32ToString) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Int32ToUint8Clamped_0(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_IntPtrToBoolean_0(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_IntPtrToNumber_0(
        this: *mut Self,
        node: *mut IntPtrToNumber,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_a563(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadDoubleDataViewElement_0(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadDoubleDataViewElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadDoubleDataViewElement_1(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadDoubleDataViewElement_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadDoubleDataViewElement_2(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 2).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadDoubleTypedArrayElement_0(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadDoubleTypedArrayElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadDoubleTypedArrayElement_1(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(&raw mut (*node).base.base, 1).node(), false);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadFixedArrayElement_0(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadFixedArrayElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadFixedArrayElement_1(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadFixedDoubleArrayElement_0(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadFixedDoubleArrayElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadFixedDoubleArrayElement_1(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_e59f(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_84ea(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_84ea(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadInt32DataViewElement_0(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadInt32DataViewElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadInt32DataViewElement_1(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadInt32DataViewElement_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadInt32DataViewElement_2(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 2).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_a3c7(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadSignedIntTypedArrayElement_0(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadSignedIntTypedArrayElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadSignedIntTypedArrayElement_1(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(&raw mut (*node).base.base, 1).node(), false);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadUint32DataViewElement_0(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadUint32DataViewElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadUint32DataViewElement_1(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadUint32DataViewElement_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_LoadUint32DataViewElement_2(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 2).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_1b57(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_1a09(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_0cc7(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_0cc7(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(&raw mut (*node).base.base, 1).node(), false);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_MapPrototypeGetInt32Key_0(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_MapPrototypeGetInt32Key_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_MapPrototypeGetInt32Key_1(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_MaybeGrowFastElements_0(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_MaybeGrowFastElements_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_MaybeGrowFastElements_1(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_MaybeGrowFastElements_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_MaybeGrowFastElements_2(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(&raw mut (*node).base.base, 2).node(), false);
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_MaybeGrowFastElements_3(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_MaybeGrowFastElements_3(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
    ) {
        ValueNode::set_can_truncate_to_int32(NodeBase::input(&raw mut (*node).base.base, 3).node(), false);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_NewConsString_0(this: *mut Self, node: *mut NewConsString) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_bf32(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_fcec(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_fcec(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleDataViewElement_0(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleDataViewElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleDataViewElement_1(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleDataViewElement_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleDataViewElement_2(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 2).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleDataViewElement_3(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleDataViewElement_3(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 3).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleTypedArrayElement_0(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleTypedArrayElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleTypedArrayElement_1(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleTypedArrayElement_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleTypedArrayElement_2(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 2).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_66b1(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_ea5d(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_ea5d(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_1856(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_922a(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_922a(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreFixedDoubleArrayElement_0(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreFixedDoubleArrayElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreFixedDoubleArrayElement_1(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreFixedDoubleArrayElement_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreFixedDoubleArrayElement_2(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 2).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreFixedDoubleArrayHole_0(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreFixedDoubleArrayHole_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreFixedDoubleArrayHole_1(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_acec(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_33c8(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_33c8(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_b6a7(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_b6a7(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 2).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreFloat64_0(this: *mut Self, node: *mut StoreFloat64) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreFloat64_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreFloat64_1(this: *mut Self, node: *mut StoreFloat64) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreFloat64ContextCell_0(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreFloat64ContextCell_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreFloat64ContextCell_1(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32_0(this: *mut Self, node: *mut StoreInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32_1(this: *mut Self, node: *mut StoreInt32) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32ContextCell_0(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32ContextCell_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32ContextCell_1(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32DataViewElement_0(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32DataViewElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32DataViewElement_1(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32DataViewElement_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32DataViewElement_2(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 2).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32DataViewElement_3(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32DataViewElement_3(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 3).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_e39b(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_18f3(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_18f3(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreIntTypedArrayElement_0(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreIntTypedArrayElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreIntTypedArrayElement_1(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreIntTypedArrayElement_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StoreIntTypedArrayElement_2(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 2).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StringAt_0(this: *mut Self, node: *mut StringAt) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StringAt_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StringAt_1(this: *mut Self, node: *mut StringAt) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StringSlice_0(this: *mut Self, node: *mut StringSlice) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StringSlice_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StringSlice_1(this: *mut Self, node: *mut StringSlice) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StringSlice_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StringSlice_2(this: *mut Self, node: *mut StringSlice) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 2).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StringSubstring_0(
        this: *mut Self,
        node: *mut StringSubstring,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StringSubstring_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StringSubstring_1(
        this: *mut Self,
        node: *mut StringSubstring,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 1).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StringSubstring_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_StringSubstring_2(
        this: *mut Self,
        node: *mut StringSubstring,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 2).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Switch_0(this: *mut Self, node: *mut Switch) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_TransitionAndStoreArrayElement_0(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_TransitionAndStoreArrayElement_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_TransitionAndStoreArrayElement_1(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base, 1).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_8c77(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_c544(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_TruncateUint32ToInt32_0(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Uint32ToNumber_0(
        this: *mut Self,
        node: *mut Uint32ToNumber,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_Uint32ToUint8Clamped_0(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeFloat64ToHoleyFloat64_0(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeHoleyFloat64ToFloat64_0(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeInt32ToUint32_0(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeSmiTagFloat64_0(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeSmiTagHoleyFloat64_0(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeSmiTagInt32_0(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeSmiTagIntPtr_0(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeSmiTagUint32_0(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UpdateJSArrayLength_0(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 0).node(),
            false,
        );
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UpdateJSArrayLength_1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UpdateJSArrayLength_1(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UpdateJSArrayLength_2(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForFixedInputNodes_UpdateJSArrayLength_2(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
    ) {
        ValueNode::set_can_truncate_to_int32(
            NodeBase::input(&raw mut (*node).base.base.base.base.base.base, 2).node(),
            false,
        );
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_AllocateElementsArray(
        this: *mut Self,
        node: *mut AllocateElementsArray,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_AllocateElementsArray_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_AssertInt32(this: *mut Self, node: *mut AssertInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_AssertInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_AssertRangeFloat64(this: *mut Self, node: *mut AssertRangeFloat64) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_AssertRangeFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_AssertRangeInt32(this: *mut Self, node: *mut AssertRangeInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_AssertRangeInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BranchIfFloat64Compare(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfFloat64Compare_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BranchIfFloat64IsHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfFloat64IsHole_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BranchIfFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_feed(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BranchIfFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfFloat64ToBooleanTrue_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_9799(this: *mut Self, node: *mut BranchIfHoleyFloat64ToBooleanTrue) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_b3b9(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BranchIfInt32BitwiseAndNonZero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfInt32BitwiseAndNonZero_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BranchIfInt32Compare(this: *mut Self, node: *mut BranchIfInt32Compare) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfInt32Compare_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BranchIfInt32ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfInt32ToBooleanTrue_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BranchIfIntPtrToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfIntPtrToBooleanTrue_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BranchIfTypedArrayBounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfTypedArrayBounds_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BranchIfUint32Compare(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BranchIfUint32Compare_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_BuiltinStringFromCharCode_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_0a38(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_ed77(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_ChangeFloat64ToHoleyFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_ChangeInt32ToFloat64(this: *mut Self, node: *mut ChangeInt32ToFloat64) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_ChangeInt32ToFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_ChangeInt32ToHoleyFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_ChangeIntPtrToFloat64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_ChangeIntPtrToFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_ChangeUint32ToFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_ChangeUint32ToFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_ChangeUint32ToHoleyFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckCacheIndicesNotCleared_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckFloat64IsSmi(this: *mut Self, node: *mut CheckFloat64IsSmi) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckFloat64IsSmi_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckFloat64SameValue(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckFloat64SameValue_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckHoleyFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckHoleyFloat64IsSmi_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_64ab(this: *mut Self, node: *mut CheckHoleyFloat64NotHoleOrUndefined) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_a3d7(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckInt32Condition(this: *mut Self, node: *mut CheckInt32Condition) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckInt32Condition_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckInt32IsSmi(this: *mut Self, node: *mut CheckInt32IsSmi) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckInt32IsSmi_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckIntPtrIsSmi(this: *mut Self, node: *mut CheckIntPtrIsSmi) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckIntPtrIsSmi_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckJSDataViewBounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckJSDataViewBounds_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckTypedArrayBounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckTypedArrayBounds_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckUint32IsSmi(this: *mut Self, node: *mut CheckUint32IsSmi) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckUint32IsSmi_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckValueEqualsInt32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckValueEqualsInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedFloat64ToInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedFloat64ToSmiSizedInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedFloat64ToUint32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedHoleyFloat64ToFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedHoleyFloat64ToInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_dd5b(this: *mut Self, node: *mut CheckedHoleyFloat64ToSmiSizedInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_7a23(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedHoleyFloat64ToUint32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedInt32ToUint32(this: *mut Self, node: *mut CheckedInt32ToUint32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedInt32ToUint32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedIntPtrToInt32(this: *mut Self, node: *mut CheckedIntPtrToInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedIntPtrToInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedIntPtrToUint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedIntPtrToUint32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedSmiSizedInt32(this: *mut Self, node: *mut CheckedSmiSizedInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiSizedInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedSmiTagFloat64(this: *mut Self, node: *mut CheckedSmiTagFloat64) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiTagFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiTagHoleyFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedSmiTagInt32(this: *mut Self, node: *mut CheckedSmiTagInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiTagInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedSmiTagIntPtr(this: *mut Self, node: *mut CheckedSmiTagIntPtr) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiTagIntPtr_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedSmiTagUint32(this: *mut Self, node: *mut CheckedSmiTagUint32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedSmiTagUint32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CheckedUint32ToInt32(this: *mut Self, node: *mut CheckedUint32ToInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CheckedUint32ToInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_CreateFastArrayElements_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Abs(this: *mut Self, node: *mut Float64Abs) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Abs_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Add(this: *mut Self, node: *mut Float64Add) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Add_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Compare(this: *mut Self, node: *mut Float64Compare) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Compare_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64CountLeadingZeros_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Divide(this: *mut Self, node: *mut Float64Divide) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Divide_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Exponentiate(this: *mut Self, node: *mut Float64Exponentiate) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Exponentiate_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Ieee754Binary(this: *mut Self, node: *mut Float64Ieee754Binary) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Ieee754Binary_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Ieee754Unary(this: *mut Self, node: *mut Float64Ieee754Unary) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Ieee754Unary_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Max(this: *mut Self, node: *mut Float64Max) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Max_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Min(this: *mut Self, node: *mut Float64Min) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Min_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Modulus(this: *mut Self, node: *mut Float64Modulus) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Modulus_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Multiply(this: *mut Self, node: *mut Float64Multiply) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Multiply_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Negate(this: *mut Self, node: *mut Float64Negate) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Negate_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Round(this: *mut Self, node: *mut Float64Round) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Round_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64RoundToFloat32(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64RoundToFloat32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64SameValue(this: *mut Self, node: *mut Float64SameValue) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64SameValue_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64SpeculateSafeAdd_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Sqrt(this: *mut Self, node: *mut Float64Sqrt) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Sqrt_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64Subtract(this: *mut Self, node: *mut Float64Subtract) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64Subtract_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64ToBoolean(this: *mut Self, node: *mut Float64ToBoolean) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64ToBoolean_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64ToSilencedFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64ToString(this: *mut Self, node: *mut Float64ToString) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64ToString_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64ToTagged(this: *mut Self, node: *mut Float64ToTagged) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64ToTagged_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Float64ToUint8Clamped(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Float64ToUint8Clamped_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_HoleyFloat64IsUndefinedOrHole_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_HoleyFloat64ToTagged(this: *mut Self, node: *mut HoleyFloat64ToTagged) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_HoleyFloat64ToTagged_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32AbsWithOverflow(this: *mut Self, node: *mut Int32AbsWithOverflow) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32AbsWithOverflow_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32Add(this: *mut Self, node: *mut Int32Add) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Add_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32AddWithOverflow(this: *mut Self, node: *mut Int32AddWithOverflow) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32AddWithOverflow_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32BitwiseAnd(this: *mut Self, node: *mut Int32BitwiseAnd) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseAnd_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32BitwiseNot(this: *mut Self, node: *mut Int32BitwiseNot) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseNot_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32BitwiseOr(this: *mut Self, node: *mut Int32BitwiseOr) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseOr_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32BitwiseXor(this: *mut Self, node: *mut Int32BitwiseXor) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32BitwiseXor_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32Compare(this: *mut Self, node: *mut Int32Compare) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Compare_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32CountLeadingZeros(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32CountLeadingZeros_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32Decrement(this: *mut Self, node: *mut Int32Decrement) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Decrement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32DecrementWithOverflow_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32Divide(this: *mut Self, node: *mut Int32Divide) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Divide_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32DivideWithOverflow_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32Increment(this: *mut Self, node: *mut Int32Increment) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Increment_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32IncrementWithOverflow_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ModulusWithOverflow_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32Multiply(this: *mut Self, node: *mut Int32Multiply) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Multiply_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32MultiplyOverflownBits_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32MultiplyWithOverflow_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32NegateWithOverflow_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32ShiftLeft(this: *mut Self, node: *mut Int32ShiftLeft) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftLeft_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32ShiftRight(this: *mut Self, node: *mut Int32ShiftRight) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftRight_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32ShiftRightLogical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ShiftRightLogical_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32Subtract(this: *mut Self, node: *mut Int32Subtract) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32Subtract_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32SubtractWithOverflow_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32ToBoolean(this: *mut Self, node: *mut Int32ToBoolean) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ToBoolean_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32ToNumber(this: *mut Self, node: *mut Int32ToNumber) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ToNumber_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32ToString(this: *mut Self, node: *mut Int32ToString) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ToString_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Int32ToUint8Clamped(this: *mut Self, node: *mut Int32ToUint8Clamped) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Int32ToUint8Clamped_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_IntPtrToBoolean(this: *mut Self, node: *mut IntPtrToBoolean) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_IntPtrToBoolean_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_IntPtrToNumber(this: *mut Self, node: *mut IntPtrToNumber) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_IntPtrToNumber_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_b9fb(this: *mut Self, node: *mut LoadDoubleConstantTypedArrayElement) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_a563(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadDoubleDataViewElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadDoubleTypedArrayElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_LoadFixedArrayElement(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadFixedArrayElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadFixedDoubleArrayElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_e59f(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadInt32DataViewElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_c14d(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_a3c7(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadSignedIntTypedArrayElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_LoadUint32DataViewElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_f0c7(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_1b57(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_1a09(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_MapPrototypeGetInt32Key_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_MaybeGrowFastElements_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_NewConsString(this: *mut Self, node: *mut NewConsString) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_NewConsString_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_9c9a(this: *mut Self, node: *mut StoreDoubleConstantTypedArrayElement) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_bf32(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleDataViewElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreDoubleTypedArrayElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_0b3f(this: *mut Self, node: *mut StoreFixedArrayElementNoWriteBarrier) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_66b1(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_99e8(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_1856(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreFixedDoubleArrayElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreFixedDoubleArrayHole_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_e275(this: *mut Self, node: *mut StoreFixedHoleyDoubleArrayElement) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_acec(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StoreFloat64(this: *mut Self, node: *mut StoreFloat64) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreFloat64ContextCell_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StoreInt32(this: *mut Self, node: *mut StoreInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StoreInt32ContextCell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32ContextCell_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreInt32DataViewElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_2696(this: *mut Self, node: *mut StoreIntConstantTypedArrayElement) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_e39b(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StoreIntTypedArrayElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StringAt(this: *mut Self, node: *mut StringAt) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StringAt_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StringSlice(this: *mut Self, node: *mut StringSlice) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StringSlice_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_StringSubstring(this: *mut Self, node: *mut StringSubstring) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_StringSubstring_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Switch(this: *mut Self, node: *mut Switch) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Switch_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_TransitionAndStoreArrayElement_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_8c77(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_875b(this: *mut Self, node: *mut TruncateHoleyFloat64AsSafeIntToInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_c544(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_TruncateUint32ToInt32(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_TruncateUint32ToInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Uint32ToNumber(this: *mut Self, node: *mut Uint32ToNumber) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Uint32ToNumber_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_Uint32ToUint8Clamped(this: *mut Self, node: *mut Uint32ToUint8Clamped) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_Uint32ToUint8Clamped_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeFloat64ToHoleyFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeHoleyFloat64ToFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_UnsafeInt32ToUint32(this: *mut Self, node: *mut UnsafeInt32ToUint32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeInt32ToUint32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_UnsafeSmiTagFloat64(this: *mut Self, node: *mut UnsafeSmiTagFloat64) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeSmiTagFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeSmiTagHoleyFloat64_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_UnsafeSmiTagInt32(this: *mut Self, node: *mut UnsafeSmiTagInt32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeSmiTagInt32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_UnsafeSmiTagIntPtr(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeSmiTagIntPtr_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_UnsafeSmiTagUint32(this: *mut Self, node: *mut UnsafeSmiTagUint32) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UnsafeSmiTagUint32_0(this, node);
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32Inputs_UpdateJSArrayLength(this: *mut Self, node: *mut UpdateJSArrayLength) {
        Self::UnsetCanTruncateToInt32ForFixedInputNodes_UpdateJSArrayLength_0(this, node);
    }

    #[inline]
    pub unsafe fn ProcessSingleInputSpecialNode(this: *mut Self, node: *mut ValueNode) -> ProcessResult {
        if !ValueNode::can_truncate_to_int32(node) {
            let input_node = NodeBase::input_node(&raw mut (*node).base.base, 0);
            if ValueNode::value_representation(input_node) != value_representation::kTagged {
                ValueNode::set_can_truncate_to_int32(input_node, false);
            }
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UnsetCanTruncateToInt32ForDeoptFrameInput(this: *mut Self, node: *mut ValueNode) {
        // TODO(victorgomes): Technically if node is in the int32 range, this use
        // would still allow truncation.
        if !ValueNode::is_tagged(node) {
            ValueNode::set_can_truncate_to_int32(node, false);
        }
    }
}

// This pass performs the truncation optimization by replacing floating-point
// operations with their more efficient integer-based equivalents.
//
// A node is truncated if, and only if, both of these conditions are met:
//  1. It is marked with the `CanTruncateToInt32` flag.
//  2. All of its inputs have already been converted/truncated to int32.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TruncationProcessor {
    pub reducer_: MaglevReducer_TruncationProcessor,
    pub current_node_index_: i32,
    pub current_node_: *mut NodeBase,
}

impl TruncationProcessor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevReducer_TruncationProcessor::dtor(&raw mut (*this).reducer_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph) {
        MaglevReducer_TruncationProcessor::ctor(
            &raw mut (*this).reducer_,
            this,
            graph,
            std::ptr::null_mut::<MaglevCompilationUnit>(),
        );
        (*this).current_node_index_ = 0;
    }

    #[inline]
    pub unsafe fn Process_Abort(this: *mut Self, node: *mut Abort, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(
        this: *mut Self,
        node: *mut AllocateElementsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock(
        this: *mut Self,
        node: *mut AllocationBlock,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(
        this: *mut Self,
        node: *mut ArgumentsElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength(
        this: *mut Self,
        node: *mut ArgumentsLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertInt32(
        this: *mut Self,
        node: *mut AssertInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled(
        this: *mut Self,
        node: *mut AssertPeeled,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64(
        this: *mut Self,
        node: *mut AssertRangeFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32(
        this: *mut Self,
        node: *mut AssertRangeInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(
        this: *mut Self,
        node: *mut AssumeMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeType(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(
        this: *mut Self,
        node: *mut BigIntBinaryOperation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(
        this: *mut Self,
        node: *mut BigIntCompare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(
        this: *mut Self,
        node: *mut BigIntNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64Compare(
        this: *mut Self,
        node: *mut BranchIfFloat64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_2a20(
        this: *mut Self,
        node: *mut BranchIfHoleyFloat64ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32BitwiseAndNonZero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32Compare(
        this: *mut Self,
        node: *mut BranchIfInt32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfIntPtrToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfJSReceiver(
        this: *mut Self,
        node: *mut BranchIfJSReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfReferenceEqual(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfRootConstant(
        this: *mut Self,
        node: *mut BranchIfRootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfSmi(
        this: *mut Self,
        node: *mut BranchIfSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfTypedArrayBounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUint32Compare(
        this: *mut Self,
        node: *mut BranchIfUint32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndefinedOrNull(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndetectable(
        this: *mut Self,
        node: *mut BranchIfUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_dd35(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Call(this: *mut Self, node: *mut Call, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs(
        this: *mut Self,
        node: *mut CallForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction(
        this: *mut Self,
        node: *mut CallKnownApiFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin(
        this: *mut Self,
        node: *mut CallKnownBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction(
        this: *mut Self,
        node: *mut CallKnownJSFunction,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallRuntime(
        this: *mut Self,
        node: *mut CallRuntime,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallSelf(
        this: *mut Self,
        node: *mut CallSelf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(
        this: *mut Self,
        node: *mut CallWithArrayLike,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread(
        this: *mut Self,
        node: *mut CallWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult(
        this: *mut Self,
        node: *mut CheckConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue(
        this: *mut Self,
        node: *mut CheckDynamicValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(
        this: *mut Self,
        node: *mut CheckFloat64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject(
        this: *mut Self,
        node: *mut CheckHeapObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi(
        this: *mut Self,
        node: *mut CheckHoleyFloat64IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_517b(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(
        this: *mut Self,
        node: *mut CheckHomomorphicMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(
        this: *mut Self,
        node: *mut CheckInstanceType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(
        this: *mut Self,
        node: *mut CheckInt32Condition,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi(
        this: *mut Self,
        node: *mut CheckIntPtrIsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(
        this: *mut Self,
        node: *mut CheckJSDataViewBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(
        this: *mut Self,
        node: *mut CheckMaglevType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole(
        this: *mut Self,
        node: *mut CheckNotHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined(
        this: *mut Self,
        node: *mut CheckNotUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckString(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds(
        this: *mut Self,
        node: *mut CheckTypedArrayBounds,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid(
        this: *mut Self,
        node: *mut CheckTypedArrayValid,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi(
        this: *mut Self,
        node: *mut CheckUint32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValue(
        this: *mut Self,
        node: *mut CheckValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(
        this: *mut Self,
        node: *mut CheckValueEqualsInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(
        this: *mut Self,
        node: *mut CheckValueEqualsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_209e(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32(
        this: *mut Self,
        node: *mut CheckedInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32(
        this: *mut Self,
        node: *mut CheckedIntPtrToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_90ef(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_7933(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(
        this: *mut Self,
        node: *mut CheckedObjectToIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement(
        this: *mut Self,
        node: *mut CheckedSmiDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement(
        this: *mut Self,
        node: *mut CheckedSmiIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedSmiSizedInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConsStringMap(
        this: *mut Self,
        node: *mut ConsStringMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstantGapMove(
        this: *mut Self,
        node: *mut ConstantGapMove,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Construct(
        this: *mut Self,
        node: *mut Construct,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread(
        this: *mut Self,
        node: *mut ConstructWithSpread,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined(
        this: *mut Self,
        node: *mut ConvertHoleToUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(
        this: *mut Self,
        node: *mut ConvertReceiver,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral(
        this: *mut Self,
        node: *mut CreateArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(
        this: *mut Self,
        node: *mut CreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(
        this: *mut Self,
        node: *mut CreateFunctionContext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral(
        this: *mut Self,
        node: *mut CreateObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral(
        this: *mut Self,
        node: *mut CreateRegExpLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Dead(this: *mut Self, node: *mut Dead, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeadValue(
        this: *mut Self,
        node: *mut DeadValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DebugBreak(
        this: *mut Self,
        node: *mut DebugBreak,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(
        this: *mut Self,
        node: *mut DefineKeyedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(
        this: *mut Self,
        node: *mut DefineNamedOwnGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(
        this: *mut Self,
        node: *mut DeleteProperty,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Deopt(this: *mut Self, node: *mut Deopt, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(
        this: *mut Self,
        node: *mut FastCreateClosure,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Abs(
        this: *mut Self,
        node: *mut Float64Abs,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Compare(
        this: *mut Self,
        node: *mut Float64Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Constant(
        this: *mut Self,
        node: *mut Float64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(
        this: *mut Self,
        node: *mut Float64Exponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(
        this: *mut Self,
        node: *mut Float64Ieee754Binary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(
        this: *mut Self,
        node: *mut Float64Ieee754Unary,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Max(
        this: *mut Self,
        node: *mut Float64Max,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Min(
        this: *mut Self,
        node: *mut Float64Min,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus(
        this: *mut Self,
        node: *mut Float64Modulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Negate(
        this: *mut Self,
        node: *mut Float64Negate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Round(
        this: *mut Self,
        node: *mut Float64Round,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32(
        this: *mut Self,
        node: *mut Float64RoundToFloat32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue(
        this: *mut Self,
        node: *mut Float64SameValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt(
        this: *mut Self,
        node: *mut Float64Sqrt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean(
        this: *mut Self,
        node: *mut Float64ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(
        this: *mut Self,
        node: *mut Float64ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(
        this: *mut Self,
        node: *mut Float64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped(
        this: *mut Self,
        node: *mut Float64ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInNext(
        this: *mut Self,
        node: *mut ForInNext,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(
        this: *mut Self,
        node: *mut ForInPrepare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(
        this: *mut Self,
        node: *mut FulfillPromise,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GapMove(this: *mut Self, node: *mut GapMove, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore(
        this: *mut Self,
        node: *mut GeneratorStore,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(
        this: *mut Self,
        node: *mut GenericAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(
        this: *mut Self,
        node: *mut GenericBitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(
        this: *mut Self,
        node: *mut GenericBitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(
        this: *mut Self,
        node: *mut GenericBitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(
        this: *mut Self,
        node: *mut GenericBitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(
        this: *mut Self,
        node: *mut GenericDecrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(
        this: *mut Self,
        node: *mut GenericDivide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(
        this: *mut Self,
        node: *mut GenericEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(
        this: *mut Self,
        node: *mut GenericExponentiate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(
        this: *mut Self,
        node: *mut GenericGreaterThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(
        this: *mut Self,
        node: *mut GenericIncrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(
        this: *mut Self,
        node: *mut GenericLessThan,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(
        this: *mut Self,
        node: *mut GenericLessThanOrEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(
        this: *mut Self,
        node: *mut GenericModulus,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(
        this: *mut Self,
        node: *mut GenericMultiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(
        this: *mut Self,
        node: *mut GenericNegate,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(
        this: *mut Self,
        node: *mut GenericShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(
        this: *mut Self,
        node: *mut GenericShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(
        this: *mut Self,
        node: *mut GenericStrictEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(
        this: *mut Self,
        node: *mut GenericSubtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_6f20(
        this: *mut Self,
        node: *mut GetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetIterator(
        this: *mut Self,
        node: *mut GetIterator,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(
        this: *mut Self,
        node: *mut GetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue(
        this: *mut Self,
        node: *mut GetSecondReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(
        this: *mut Self,
        node: *mut GetTemplateObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(
        this: *mut Self,
        node: *mut HasInPrototypeChain,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HeapConstant(
        this: *mut Self,
        node: *mut HeapConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant(
        this: *mut Self,
        node: *mut HoleyFloat64Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(
        this: *mut Self,
        node: *mut HoleyFloat64ToTagged,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Identity(
        this: *mut Self,
        node: *mut Identity,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InitialValue(
        this: *mut Self,
        node: *mut InitialValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation(
        this: *mut Self,
        node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow(
        this: *mut Self,
        node: *mut Int32AbsWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Add(
        this: *mut Self,
        node: *mut Int32Add,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot(
        this: *mut Self,
        node: *mut Int32BitwiseNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Compare(
        this: *mut Self,
        node: *mut Int32Compare,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Constant(
        this: *mut Self,
        node: *mut Int32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros(
        this: *mut Self,
        node: *mut Int32CountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement(
        this: *mut Self,
        node: *mut Int32Decrement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Divide(
        this: *mut Self,
        node: *mut Int32Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Increment(
        this: *mut Self,
        node: *mut Int32Increment,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply(
        this: *mut Self,
        node: *mut Int32Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract(
        this: *mut Self,
        node: *mut Int32Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean(
        this: *mut Self,
        node: *mut Int32ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(
        this: *mut Self,
        node: *mut Int32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(
        this: *mut Self,
        node: *mut Int32ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped(
        this: *mut Self,
        node: *mut Int32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant(
        this: *mut Self,
        node: *mut IntPtrConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean(
        this: *mut Self,
        node: *mut IntPtrToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(
        this: *mut Self,
        node: *mut IntPtrToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Jump(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(
        this: *mut Self,
        node: *mut LoadDictionaryField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_155b(
        this: *mut Self,
        node: *mut LoadDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength(
        this: *mut Self,
        node: *mut LoadEnumCacheLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(
        this: *mut Self,
        node: *mut LoadGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32(
        this: *mut Self,
        node: *mut LoadInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(
        this: *mut Self,
        node: *mut LoadNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_76c3(
        this: *mut Self,
        node: *mut LoadSignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_2611(
        this: *mut Self,
        node: *mut LoadUnsignedIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LogicalNot(
        this: *mut Self,
        node: *mut LogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(
        this: *mut Self,
        node: *mut MapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NewConsString(
        this: *mut Self,
        node: *mut NewConsString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NumberToString(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(
        this: *mut Self,
        node: *mut ObjectIsArray,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode(this, node, state);
        Self::PostProcessNode(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument(
        this: *mut Self,
        node: *mut ProcessWasmArgument,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RegisterInput(
        this: *mut Self,
        node: *mut RegisterInput,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RestLength(
        this: *mut Self,
        node: *mut RestLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Retain(this: *mut Self, node: *mut Retain, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Return(this: *mut Self, node: *mut Return, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue(
        this: *mut Self,
        node: *mut ReturnedValue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RootConstant(
        this: *mut Self,
        node: *mut RootConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_d3c2(
        this: *mut Self,
        node: *mut SetContinuationPreservedEmbedderData,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(
        this: *mut Self,
        node: *mut SetKeyedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(
        this: *mut Self,
        node: *mut SetNamedGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage(
        this: *mut Self,
        node: *mut SetPendingMessage,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(
        this: *mut Self,
        node: *mut SetPrototypeHas,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiConstant(
        this: *mut Self,
        node: *mut SmiConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiToString(
        this: *mut Self,
        node: *mut SmiToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_f23e(
        this: *mut Self,
        node: *mut StoreDoubleConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_2a2c(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_23a2(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_42d6(
        this: *mut Self,
        node: *mut StoreFixedHoleyDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64(
        this: *mut Self,
        node: *mut StoreFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(
        this: *mut Self,
        node: *mut StoreGlobal,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32(
        this: *mut Self,
        node: *mut StoreInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_6d61(
        this: *mut Self,
        node: *mut StoreIntConstantTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreMap(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_7c79(
        this: *mut Self,
        node: *mut StoreTrustedPointerFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringAt(
        this: *mut Self,
        node: *mut StringAt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringConcat(
        this: *mut Self,
        node: *mut StringConcat,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringEqual(
        this: *mut Self,
        node: *mut StringEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(
        this: *mut Self,
        node: *mut StringIndexOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLength(
        this: *mut Self,
        node: *mut StringLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSlice(
        this: *mut Self,
        node: *mut StringSlice,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(
        this: *mut Self,
        node: *mut StringSubstring,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Switch(this: *mut Self, node: *mut Switch, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedEqual(
        this: *mut Self,
        node: *mut TaggedEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedIndexConstant(
        this: *mut Self,
        node: *mut TaggedIndexConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedNotEqual(
        this: *mut Self,
        node: *mut TaggedNotEqual,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(
        this: *mut Self,
        node: *mut TestInstanceOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf(
        this: *mut Self,
        node: *mut TestTypeOf,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable(
        this: *mut Self,
        node: *mut TestUndetectable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_ControlNode_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(
        this: *mut Self,
        node: *mut ThrowIfNotCallable,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_077f(
        this: *mut Self,
        node: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(
        this: *mut Self,
        node: *mut ToNumberOrNumeric,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToObject(
        this: *mut Self,
        node: *mut ToObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToString(
        this: *mut Self,
        node: *mut ToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Trap(this: *mut Self, node: *mut Trap, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_f831(
        this: *mut Self,
        node: *mut TruncateCheckedNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_6c7e(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ba9d(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64AsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32(
        this: *mut Self,
        node: *mut TruncateUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_2dbe(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberAsSafeIntToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_30c6(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant(
        this: *mut Self,
        node: *mut TrustedConstant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert(
        this: *mut Self,
        node: *mut TurbofanStaticAssert,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant(
        this: *mut Self,
        node: *mut Uint32Constant,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(
        this: *mut Self,
        node: *mut Uint32ToNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped(
        this: *mut Self,
        node: *mut Uint32ToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32(
        this: *mut Self,
        node: *mut UnsafeInt32ToUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_3bd4(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper(
        this: *mut Self,
        node: *mut UnwrapStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(
        this: *mut Self,
        node: *mut UpdateJSArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_VirtualObject(
        this: *mut Self,
        node: *mut VirtualObject,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, node as *mut Node, state);
        Self::PostProcessNode_Node_ptr(this, node as *mut Node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(
        this: *mut Self,
        node: *mut WeakMapPrototypeGet,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Float64Add, state: *const ProcessingState) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessFloat64BinaryOp_Int32Add_Float64Add(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract_ptr(
        this: *mut Self,
        node: *mut Float64Subtract,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessFloat64BinaryOp_Int32Subtract_Float64Subtract(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply_ptr(
        this: *mut Self,
        node: *mut Float64Multiply,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessFloat64BinaryOp_Int32Multiply_Float64Multiply(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Divide_ptr(
        this: *mut Self,
        node: *mut Float64Divide,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessFloat64BinaryOp_Int32Divide_Float64Divide(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::ProcessTruncatedConversion(this, &raw mut (*node).base.base.base.base);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::ProcessTruncatedConversion(this, &raw mut (*node).base.base.base.base);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::ProcessTruncatedConversion(this, &raw mut (*node).base.base.base.base);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::ProcessTruncatedConversion(this, &raw mut (*node).base.base.base.base);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessInt32ArithmeticOperationWithOverflow_Int32AddWithOverflow(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessInt32ArithmeticOperationWithOverflow_Int32SubtractWithOverflow(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow_ptr(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessInt32MultiplyWithOverflow(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation_Int32BitwiseAnd(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation_Int32BitwiseOr(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft_ptr(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation_Int32ShiftLeft(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor_ptr(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation_Int32BitwiseXor(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRight,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation_Int32ShiftRight(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical_ptr(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base, state);
        let result = Self::ProcessInt32BitwiseBinaryOperation_Int32ShiftRightLogical(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base);
        result
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd_ptr(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let _current_node = rt::scoped(ScopedModification_NodeBase_ptr::new(
            &raw mut (*this).current_node_,
            &raw mut (*node).base.base.base.base.base.base.base,
        ));
        Self::PreProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base, state);
        Self::ProcessFloat64SpeculateSafeAdd(this, node);
        Self::PostProcessNode_Node_ptr(this, &raw mut (*node).base.base.base.base.base.base);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn GetDeoptFrameForEagerDeopt(this: *mut Self) -> *mut DeoptFrame {
        DeoptInfo::top_frame(NodeBase::eager_deopt_info(Self::current_node(this)) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn current_node(this: *const Self) -> *mut NodeBase {
        rt::check!(!(*this).current_node_.is_null(), V8_Fatal, c"(current_node_) != nullptr");
        (*this).current_node_
    }

    #[inline]
    pub unsafe fn IsSafeIntInputOrPhi(this: *mut Self, node: *mut ValueNode, index: i32) -> bool {
        let input = NodeBase::input_node(&raw mut (*node).base.base, index);
        if NodeBase::Is_Phi(&raw const (*input).base.base) {
            return true;
        }
        if NodeBase::is_conversion(&raw const (*input).base.base) {
            return Self::IsSafeIntInputOrPhi(this, input, 0);
        }
        ValueNode::GetStaticRange(input).IsSafeInt()
    }

    #[inline]
    pub unsafe fn ProcessFloat64SpeculateSafeAdd(this: *mut Self, node: *mut Float64SpeculateSafeAdd) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            // Don't truncate this node.
            NodeBase::OverwriteWith_Float64Add(&raw mut (*node).base.base.base.base.base.base.base);
            return;
        }
        if Float64BinaryNode_Float64SpeculateSafeAdd_0::range(
            node as *const Float64BinaryNode_Float64SpeculateSafeAdd_0,
        )
        .IsSafeInt()
        {
            // Non-speculating truncation.
            Self::ProcessFloat64BinaryOp_Int32Add_Float64SpeculateSafeAdd(this, node);
            return;
        }
        // Checking both inputs are usually expensive, so we only speculate if one
        // of the inputs is already a safe int. However since truncation happens
        // before phi representation selector, we also speculate if we see a phi.
        if !Self::IsSafeIntInputOrPhi(this, &raw mut (*node).base.base.base.base.base, 0)
            && !Self::IsSafeIntInputOrPhi(this, &raw mut (*node).base.base.base.base.base, 1)
        {
            // Don't truncate this node.
            NodeBase::OverwriteWith_Float64Add(&raw mut (*node).base.base.base.base.base.base.base);
            return;
        }
        // Speculating truncation.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin_2_eac7::input_count(&raw const (*node).base.base) as i32 {
            NodeBase::change_input(
                &raw mut (*node).base.base.base.base.base.base.base,
                i,
                Self::GetSpeculatedTruncatedInt32Input(this, &raw mut (*node).base.base.base.base.base, i),
            );
            i = i.wrapping_add(1);
        }
        NodeBase::OverwriteWith_Int32Add(&raw mut (*node).base.base.base.base.base.base.base);
    }

    #[inline]
    pub unsafe fn ProcessFloat64BinaryOp_Int32Add_Float64Add(this: *mut Self, node: *mut Float64Add) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            return;
        }
        let on_2 = Self::NonInt32InputCount(this, &raw mut (*node).base.base.base.base.base);
        match on_2 {
            0 => {
                // All inputs are Int32, truncate node.
                Self::EnsureTruncatedInt32Inputs(this, &raw mut (*node).base.base.base.base.base);
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_StdoutStream_const_i8_ptr_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(
                                    op_shl_StdoutStream_PrintNodeBrief_0(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                                t_1.live(),
                                                c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                            ),
                                            c"truncating ".as_ptr() as *const [i8; 12],
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                                    ),
                                    c" to ".as_ptr() as *const [i8; 5],
                                ),
                                OpcodeToString(NodeBase::opcode_of_Int32Add),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWith_Int32Add(&raw mut (*node).base.base.base.base.base.base.base);
            }
            1 | 2 => {
                if on_2 == 1 {
                    // Convert nodes back to float64 and don't truncate.
                    Self::ConvertInputsToFloat64(this, &raw mut (*node).base.base.base.base.base);
                }
                // Don't truncate. Either a direct input (case 1) or a transitive
                // descendant of a Float64 input that hit case 1 (case 2) may have been
                // truncated to Int32, shifting its value by multiples of 2^32 and
                // invalidating the pre-truncation range cached on this node during
                // graph building. Since at least one input is not Int32, the new static
                // range would be wider than Int32 anyway, so reset it.
                Float64BinaryNode_Float64Add_0::set_range(node as *mut Float64BinaryNode_Float64Add_0, Range::All());
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessFloat64BinaryOp_Int32Add_Float64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
    ) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            return;
        }
        let on_2 = Self::NonInt32InputCount(this, &raw mut (*node).base.base.base.base.base);
        match on_2 {
            0 => {
                // All inputs are Int32, truncate node.
                Self::EnsureTruncatedInt32Inputs(this, &raw mut (*node).base.base.base.base.base);
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_StdoutStream_const_i8_ptr_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(
                                    op_shl_StdoutStream_PrintNodeBrief_0(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                                t_1.live(),
                                                c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                            ),
                                            c"truncating ".as_ptr() as *const [i8; 12],
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                                    ),
                                    c" to ".as_ptr() as *const [i8; 5],
                                ),
                                OpcodeToString(NodeBase::opcode_of_Int32Add),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWith_Int32Add(&raw mut (*node).base.base.base.base.base.base.base);
            }
            1 | 2 => {
                if on_2 == 1 {
                    // Convert nodes back to float64 and don't truncate.
                    Self::ConvertInputsToFloat64(this, &raw mut (*node).base.base.base.base.base);
                }
                // Don't truncate. Either a direct input (case 1) or a transitive
                // descendant of a Float64 input that hit case 1 (case 2) may have been
                // truncated to Int32, shifting its value by multiples of 2^32 and
                // invalidating the pre-truncation range cached on this node during
                // graph building. Since at least one input is not Int32, the new static
                // range would be wider than Int32 anyway, so reset it.
                Float64BinaryNode_Float64SpeculateSafeAdd_0::set_range(
                    node as *mut Float64BinaryNode_Float64SpeculateSafeAdd_0,
                    Range::All(),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessFloat64BinaryOp_Int32Divide_Float64Divide(this: *mut Self, node: *mut Float64Divide) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            return;
        }
        let on_2 = Self::NonInt32InputCount(this, &raw mut (*node).base.base.base.base.base);
        match on_2 {
            0 => {
                // All inputs are Int32, truncate node.
                Self::EnsureTruncatedInt32Inputs(this, &raw mut (*node).base.base.base.base.base);
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_StdoutStream_const_i8_ptr_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(
                                    op_shl_StdoutStream_PrintNodeBrief_0(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                                t_1.live(),
                                                c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                            ),
                                            c"truncating ".as_ptr() as *const [i8; 12],
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                                    ),
                                    c" to ".as_ptr() as *const [i8; 5],
                                ),
                                OpcodeToString(NodeBase::opcode_of_Int32Divide),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWith_Int32Divide(&raw mut (*node).base.base.base.base.base.base.base);
            }
            1 | 2 => {
                if on_2 == 1 {
                    // Convert nodes back to float64 and don't truncate.
                    Self::ConvertInputsToFloat64(this, &raw mut (*node).base.base.base.base.base);
                }
                // Don't truncate. Either a direct input (case 1) or a transitive
                // descendant of a Float64 input that hit case 1 (case 2) may have been
                // truncated to Int32, shifting its value by multiples of 2^32 and
                // invalidating the pre-truncation range cached on this node during
                // graph building. Since at least one input is not Int32, the new static
                // range would be wider than Int32 anyway, so reset it.
                Float64BinaryNode_Float64Divide_3::set_range(
                    node as *mut Float64BinaryNode_Float64Divide_3,
                    Range::All(),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessFloat64BinaryOp_Int32Multiply_Float64Multiply(this: *mut Self, node: *mut Float64Multiply) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            return;
        }
        let on_2 = Self::NonInt32InputCount(this, &raw mut (*node).base.base.base.base.base);
        match on_2 {
            0 => {
                // All inputs are Int32, truncate node.
                Self::EnsureTruncatedInt32Inputs(this, &raw mut (*node).base.base.base.base.base);
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_StdoutStream_const_i8_ptr_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(
                                    op_shl_StdoutStream_PrintNodeBrief_0(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                                t_1.live(),
                                                c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                            ),
                                            c"truncating ".as_ptr() as *const [i8; 12],
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                                    ),
                                    c" to ".as_ptr() as *const [i8; 5],
                                ),
                                OpcodeToString(NodeBase::opcode_of_Int32Multiply),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWith_Int32Multiply(&raw mut (*node).base.base.base.base.base.base.base);
            }
            1 | 2 => {
                if on_2 == 1 {
                    // Convert nodes back to float64 and don't truncate.
                    Self::ConvertInputsToFloat64(this, &raw mut (*node).base.base.base.base.base);
                }
                // Don't truncate. Either a direct input (case 1) or a transitive
                // descendant of a Float64 input that hit case 1 (case 2) may have been
                // truncated to Int32, shifting its value by multiples of 2^32 and
                // invalidating the pre-truncation range cached on this node during
                // graph building. Since at least one input is not Int32, the new static
                // range would be wider than Int32 anyway, so reset it.
                Float64BinaryNode_Float64Multiply_2::set_range(
                    node as *mut Float64BinaryNode_Float64Multiply_2,
                    Range::All(),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessFloat64BinaryOp_Int32Subtract_Float64Subtract(this: *mut Self, node: *mut Float64Subtract) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            return;
        }
        let on_2 = Self::NonInt32InputCount(this, &raw mut (*node).base.base.base.base.base);
        match on_2 {
            0 => {
                // All inputs are Int32, truncate node.
                Self::EnsureTruncatedInt32Inputs(this, &raw mut (*node).base.base.base.base.base);
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_StdoutStream_const_i8_ptr_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_c313f(
                                    op_shl_StdoutStream_PrintNodeBrief_0(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                                t_1.live(),
                                                c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                            ),
                                            c"truncating ".as_ptr() as *const [i8; 12],
                                        ),
                                        &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                                    ),
                                    c" to ".as_ptr() as *const [i8; 5],
                                ),
                                OpcodeToString(NodeBase::opcode_of_Int32Subtract),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWith_Int32Subtract(&raw mut (*node).base.base.base.base.base.base.base);
            }
            1 | 2 => {
                if on_2 == 1 {
                    // Convert nodes back to float64 and don't truncate.
                    Self::ConvertInputsToFloat64(this, &raw mut (*node).base.base.base.base.base);
                }
                // Don't truncate. Either a direct input (case 1) or a transitive
                // descendant of a Float64 input that hit case 1 (case 2) may have been
                // truncated to Int32, shifting its value by multiples of 2^32 and
                // invalidating the pre-truncation range cached on this node during
                // graph building. Since at least one input is not Int32, the new static
                // range would be wider than Int32 anyway, so reset it.
                Float64BinaryNode_Float64Subtract_1::set_range(
                    node as *mut Float64BinaryNode_Float64Subtract_1,
                    Range::All(),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessInt32ArithmeticOperationWithOverflow_Int32AddWithOverflow(
        this: *mut Self,
        node: *mut Int32AddWithOverflow,
    ) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            return;
        }
        if NodeTMixin_a1a4::opcode(&raw const (*node).base.base.base) == opcode::kInt32AddWithOverflow {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d349c(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                        t_1.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"truncating ".as_ptr() as *const [i8; 12],
                                ),
                                &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                            ),
                            c" to Int32Add".as_ptr() as *const [i8; 13],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWith(
                &raw mut (*node).base.base.base.base.base.base.base,
                opcode::kInt32Add,
                optional_OpProperties::new(nullopt),
            );
        } else {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                        t_2.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"truncating ".as_ptr() as *const [i8; 12],
                                ),
                                &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                            ),
                            c" to Int32Subtract".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWith(
                &raw mut (*node).base.base.base.base.base.base.base,
                opcode::kInt32Subtract,
                optional_OpProperties::new(nullopt),
            );
        }
    }

    #[inline]
    pub unsafe fn ProcessInt32ArithmeticOperationWithOverflow_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            return;
        }
        if NodeTMixin_5c6a::opcode(&raw const (*node).base.base.base) == opcode::kInt32AddWithOverflow {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_d349c(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                        t_1.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"truncating ".as_ptr() as *const [i8; 12],
                                ),
                                &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                            ),
                            c" to Int32Add".as_ptr() as *const [i8; 13],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWith(
                &raw mut (*node).base.base.base.base.base.base.base,
                opcode::kInt32Add,
                optional_OpProperties::new(nullopt),
            );
        } else {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                        t_2.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"truncating ".as_ptr() as *const [i8; 12],
                                ),
                                &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                            ),
                            c" to Int32Subtract".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWith(
                &raw mut (*node).base.base.base.base.base.base.base,
                opcode::kInt32Subtract,
                optional_OpProperties::new(nullopt),
            );
        }
    }

    // The product provably fits the safe-integer range, so the wrapping Int32
    // multiply matches Number multiplication followed by ToInt32 (which is how a
    // truncatable result is consumed, also erasing the minus-zero distinction).
    // Above 2^53 the two diverge, since the Number product would round.
    #[inline]
    pub unsafe fn ProcessInt32MultiplyWithOverflow(this: *mut Self, node: *mut Int32MultiplyWithOverflow) {
        if !ValueNode::can_truncate_to_int32(&raw const (*node).base.base.base.base.base) {
            return;
        }
        let product = Range::Mul(
            RefinedInputRange(NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0)),
            RefinedInputRange(NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1)),
        );
        if !product.IsSafeInt() {
            return;
        }
        if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                        op_shl_StdoutStream_PrintNodeBrief_0(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_3752a(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                    t_1.live(),
                                    c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                ),
                                c"truncating ".as_ptr() as *const [i8; 12],
                            ),
                            &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                        ),
                        c" to Int32Multiply".as_ptr() as *const [i8; 18],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                )
            };
        }
        NodeBase::OverwriteWith(
            &raw mut (*node).base.base.base.base.base.base.base,
            opcode::kInt32Multiply,
            optional_OpProperties::new(nullopt),
        );
    }

    #[inline]
    pub unsafe fn ProcessInt32BitwiseBinaryOperation_Int32BitwiseAnd(
        this: *mut Self,
        node: *mut Int32BitwiseAnd,
    ) -> ProcessResult {
        if IsCommutativeNode(NodeBase::opcode_of_Int32BitwiseAnd) {
            let left = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base.base, 0);
            if left.__Cr_to_bool_const_7d003()
                && op_eq_i32_i32_0(&raw const left, &Int32Identity(NodeBase::opcode_of_Int32BitwiseAnd))
            {
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                            t_1.live(),
                                            c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                        ),
                                        c"eliding identity ".as_ptr() as *const [i8; 18],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                                ),
                                c" with left input".as_ptr() as *const [i8; 17],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWithIdentityTo(
                    &raw mut (*node).base.base.base.base.base.base.base,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                );
                return process_result::kRemove;
            }
        }
        let right = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base.base, 1);
        if right.__Cr_to_bool_const_7d003()
            && op_eq_i32_i32_0(&raw const right, &Int32Identity(NodeBase::opcode_of_Int32BitwiseAnd))
        {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                        t_2.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"eliding identity ".as_ptr() as *const [i8; 18],
                                ),
                                &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                            ),
                            c" with right input".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWithIdentityTo(
                &raw mut (*node).base.base.base.base.base.base.base,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            );
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessInt32BitwiseBinaryOperation_Int32BitwiseOr(
        this: *mut Self,
        node: *mut Int32BitwiseOr,
    ) -> ProcessResult {
        if IsCommutativeNode(NodeBase::opcode_of_Int32BitwiseOr) {
            let left = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base.base, 0);
            if left.__Cr_to_bool_const_7d003()
                && op_eq_i32_i32_0(&raw const left, &Int32Identity(NodeBase::opcode_of_Int32BitwiseOr))
            {
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                            t_1.live(),
                                            c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                        ),
                                        c"eliding identity ".as_ptr() as *const [i8; 18],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                                ),
                                c" with left input".as_ptr() as *const [i8; 17],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWithIdentityTo(
                    &raw mut (*node).base.base.base.base.base.base.base,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                );
                return process_result::kRemove;
            }
        }
        let right = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base.base, 1);
        if right.__Cr_to_bool_const_7d003()
            && op_eq_i32_i32_0(&raw const right, &Int32Identity(NodeBase::opcode_of_Int32BitwiseOr))
        {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                        t_2.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"eliding identity ".as_ptr() as *const [i8; 18],
                                ),
                                &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                            ),
                            c" with right input".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWithIdentityTo(
                &raw mut (*node).base.base.base.base.base.base.base,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            );
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessInt32BitwiseBinaryOperation_Int32BitwiseXor(
        this: *mut Self,
        node: *mut Int32BitwiseXor,
    ) -> ProcessResult {
        if IsCommutativeNode(NodeBase::opcode_of_Int32BitwiseXor) {
            let left = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base.base, 0);
            if left.__Cr_to_bool_const_7d003()
                && op_eq_i32_i32_0(&raw const left, &Int32Identity(NodeBase::opcode_of_Int32BitwiseXor))
            {
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                            t_1.live(),
                                            c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                        ),
                                        c"eliding identity ".as_ptr() as *const [i8; 18],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                                ),
                                c" with left input".as_ptr() as *const [i8; 17],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWithIdentityTo(
                    &raw mut (*node).base.base.base.base.base.base.base,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                );
                return process_result::kRemove;
            }
        }
        let right = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base.base, 1);
        if right.__Cr_to_bool_const_7d003()
            && op_eq_i32_i32_0(&raw const right, &Int32Identity(NodeBase::opcode_of_Int32BitwiseXor))
        {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                        t_2.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"eliding identity ".as_ptr() as *const [i8; 18],
                                ),
                                &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                            ),
                            c" with right input".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWithIdentityTo(
                &raw mut (*node).base.base.base.base.base.base.base,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            );
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessInt32BitwiseBinaryOperation_Int32ShiftLeft(
        this: *mut Self,
        node: *mut Int32ShiftLeft,
    ) -> ProcessResult {
        if IsCommutativeNode(NodeBase::opcode_of_Int32ShiftLeft) {
            let left = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base.base, 0);
            if left.__Cr_to_bool_const_7d003()
                && op_eq_i32_i32_0(&raw const left, &Int32Identity(NodeBase::opcode_of_Int32ShiftLeft))
            {
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                            t_1.live(),
                                            c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                        ),
                                        c"eliding identity ".as_ptr() as *const [i8; 18],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                                ),
                                c" with left input".as_ptr() as *const [i8; 17],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWithIdentityTo(
                    &raw mut (*node).base.base.base.base.base.base.base,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                );
                return process_result::kRemove;
            }
        }
        let right = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base.base, 1);
        if right.__Cr_to_bool_const_7d003()
            && op_eq_i32_i32_0(&raw const right, &Int32Identity(NodeBase::opcode_of_Int32ShiftLeft))
        {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                        t_2.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"eliding identity ".as_ptr() as *const [i8; 18],
                                ),
                                &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                            ),
                            c" with right input".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWithIdentityTo(
                &raw mut (*node).base.base.base.base.base.base.base,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            );
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessInt32BitwiseBinaryOperation_Int32ShiftRight(
        this: *mut Self,
        node: *mut Int32ShiftRight,
    ) -> ProcessResult {
        if IsCommutativeNode(NodeBase::opcode_of_Int32ShiftRight) {
            let left = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base.base, 0);
            if left.__Cr_to_bool_const_7d003()
                && op_eq_i32_i32_0(&raw const left, &Int32Identity(NodeBase::opcode_of_Int32ShiftRight))
            {
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                            t_1.live(),
                                            c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                        ),
                                        c"eliding identity ".as_ptr() as *const [i8; 18],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                                ),
                                c" with left input".as_ptr() as *const [i8; 17],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWithIdentityTo(
                    &raw mut (*node).base.base.base.base.base.base.base,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 1),
                );
                return process_result::kRemove;
            }
        }
        let right = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base.base, 1);
        if right.__Cr_to_bool_const_7d003()
            && op_eq_i32_i32_0(&raw const right, &Int32Identity(NodeBase::opcode_of_Int32ShiftRight))
        {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                        t_2.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"eliding identity ".as_ptr() as *const [i8; 18],
                                ),
                                &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base.base),
                            ),
                            c" with right input".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWithIdentityTo(
                &raw mut (*node).base.base.base.base.base.base.base,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base.base, 0),
            );
            return process_result::kRemove;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessInt32BitwiseBinaryOperation_Int32ShiftRightLogical(
        this: *mut Self,
        node: *mut Int32ShiftRightLogical,
    ) -> ProcessResult {
        if IsCommutativeNode(NodeBase::opcode_of_Int32ShiftRightLogical) {
            let left = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base, 0);
            if left.__Cr_to_bool_const_7d003()
                && op_eq_i32_i32_0(&raw const left, &Int32Identity(NodeBase::opcode_of_Int32ShiftRightLogical))
            {
                if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                    {
                        rt::large_temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_1b923(
                                op_shl_StdoutStream_PrintNodeBrief_0(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                            t_1.live(),
                                            c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                        ),
                                        c"eliding identity ".as_ptr() as *const [i8; 18],
                                    ),
                                    &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base),
                                ),
                                c" with left input".as_ptr() as *const [i8; 17],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        )
                    };
                }
                NodeBase::OverwriteWithIdentityTo(
                    &raw mut (*node).base.base.base.base.base.base,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 1),
                );
                return process_result::kRemove;
            }
        }
        let right = NodeBase::TryGetInt32ConstantInput(&raw mut (*node).base.base.base.base.base.base, 1);
        if right.__Cr_to_bool_const_7d003()
            && op_eq_i32_i32_0(&raw const right, &Int32Identity(NodeBase::opcode_of_Int32ShiftRightLogical))
        {
            if (*v8_flags.p()).trace_maglev_truncation.to_bool() && Self::is_tracing_enabled(this) {
                {
                    rt::large_temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                            op_shl_StdoutStream_PrintNodeBrief_0(
                                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_daee8(
                                    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_0adf0(
                                        t_2.live(),
                                        c"[maglev-truncation] ".as_ptr() as *const [i8; 21],
                                    ),
                                    c"eliding identity ".as_ptr() as *const [i8; 18],
                                ),
                                &PrintNodeBrief::new(&raw const (*node).base.base.base.base.base.base),
                            ),
                            c" with right input".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    )
                };
            }
            NodeBase::OverwriteWithIdentityTo(
                &raw mut (*node).base.base.base.base.base.base,
                NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0),
            );
            return process_result::kRemove;
        }
        process_result::kContinue
    }
}
